use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use quota_core::alerts::{AlertKind, AlertTracker};
use quota_core::cache::SnapshotCache;
use quota_core::format::{countdown_window, window_name, Lang};
use quota_core::{refresh_all, Ctx, Overview, ProviderId, ProviderReport, Status};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::settings::{Settings, SettingsView};
use crate::tray;

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub reports: Mutex<Vec<ProviderReport>>,
    pub last_refresh: Mutex<Option<DateTime<Utc>>>,
    pub refreshing: AtomicBool,
    pub active_filter: Mutex<String>,
    refresh_lock: tokio::sync::Mutex<()>,
    tracker: Mutex<AlertTracker>,
    cache: SnapshotCache,
    ctx: tokio::sync::Mutex<Option<Ctx>>,
}

/// Everything the web UI renders, pushed on every change as the `snapshot` event.
#[derive(Serialize, Clone)]
pub struct AppSnapshot {
    pub reports: Vec<ProviderReport>,
    pub overview: Overview,
    pub refreshing: bool,
    pub last_refresh: Option<DateTime<Utc>>,
    pub settings: SettingsView,
    pub platform: &'static str,
    pub active_filter: String,
    pub active_agy_account: Option<String>,
}

pub fn get_active_agy_account() -> Option<String> {
    let home = dirs::home_dir()?;
    quota_core::providers::agy::detect_active_account_from_home(&home)
}

fn apply_provider_visibility(reports: &mut [ProviderReport], settings: &Settings) {
    for report in reports.iter_mut() {
        if settings.disabled.contains(&report.id) {
            *report = ProviderReport::new(report.id, Status::Disabled);
        } else if report.status == Status::Disabled {
            *report = ProviderReport::new(report.id, Status::Loading);
        }
    }
    filter_hidden_agy_reports(reports, &settings.hidden_agy_accounts);
}

fn filter_hidden_agy_reports(reports: &mut [ProviderReport], hidden: &[String]) {
    for r in reports.iter_mut() {
        if r.id != quota_core::ProviderId::Agy {
            continue;
        }
        if let Some(snap) = r.snapshot.as_mut() {
            snap.account_plans.retain(|account, _| !hidden.contains(account));
            snap.windows.retain(|w| {
                w.account
                    .as_deref()
                    .is_none_or(|acc| !hidden.iter().any(|h| h == acc))
            });
            if let Some(account_str) = snap.account.as_deref() {
                let visible: Vec<&str> = account_str
                    .split(',')
                    .map(str::trim)
                    .filter(|acc| !acc.is_empty() && !hidden.iter().any(|h| h == acc))
                    .collect();
                snap.account = if visible.is_empty() {
                    None
                } else {
                    Some(visible.join(", "))
                };
            }
            // Cached reports from previous versions used an inferred provider-wide plan.
            snap.plan = snap.account.as_ref().and_then(|account| snap.account_plans.get(account)).cloned();
        }
    }
}

fn first_visible_agy_account(reports: &[ProviderReport]) -> Option<String> {
    let agy = reports.iter().find(|r| r.id == quota_core::ProviderId::Agy)?;
    let snap = agy.snapshot.as_ref()?;
    if let Some(first_acc) = snap
        .account
        .as_deref()
        .and_then(|a| a.split(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(first_acc.to_string());
    }
    snap.windows
        .iter()
        .find_map(|w| w.account.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .map(str::to_string)
}

fn resolve_active_agy_account(reports: &[ProviderReport], hidden: &[String]) -> Option<String> {
    if let Some(active) = get_active_agy_account() {
        return (!hidden.contains(&active)).then_some(active);
    }
    if let Some(agy) = reports.iter().find(|r| r.id == quota_core::ProviderId::Agy) {
        if let Some(snap) = agy.snapshot.as_ref() {
            if snap.source == "antigravity_ls" {
                return first_visible_agy_account(reports);
            }
        }
    }
    None
}

fn cache_dir() -> std::path::PathBuf {
    dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("codexusagebar")
}

impl AppState {
    pub fn new() -> Self {
        let settings = Settings::load();
        let cache = SnapshotCache::new(cache_dir());
        // Show the last known numbers immediately; they are marked loading until the first refresh.
        let mut cached = cache.load();
        let reports = ProviderId::ALL.into_iter()
            .filter(|id| !settings.disabled.contains(id))
            .filter_map(|id| cached.remove(&id).map(|snap| (id, snap)))
            .map(|(id, snap)| {
                let mut r = ProviderReport::new(id, Status::Loading);
                r.snapshot = Some(snap);
                r
            })
            .collect();
        Self {
            settings: Mutex::new(settings),
            reports: Mutex::new(reports),
            last_refresh: Mutex::new(None),
            refreshing: AtomicBool::new(false),
            refresh_lock: tokio::sync::Mutex::new(()),
            active_filter: Mutex::new("all".to_string()),
            tracker: Mutex::new(AlertTracker::load(cache_dir())),
            cache,
            ctx: tokio::sync::Mutex::new(None),
        }
    }

    pub fn snapshot(&self) -> AppSnapshot {
        let settings = self.settings.lock().unwrap();
        let mut reports = self.reports.lock().unwrap().clone();
        apply_provider_visibility(&mut reports, &settings);
        let mut active_filter = self.active_filter.lock().unwrap().clone();
        if let Some(account) = active_filter.strip_prefix("account:").and_then(|f| f.split('#').next()) {
            let has_account = reports.iter().any(|r| r.id == quota_core::ProviderId::Agy
                && r.snapshot.as_ref().is_some_and(|s| {
                    s.windows.iter().any(|w| w.account.as_deref() == Some(account))
                        || s.account.as_deref().is_some_and(|accounts| accounts.split(',').any(|a| a.trim() == account))
                }));
            if !has_account {
                active_filter = "all".to_string();
            }
        }
        let active_agy_account = resolve_active_agy_account(&reports, &settings.hidden_agy_accounts);
        AppSnapshot {
            overview: Overview::from_reports(&reports, &settings.thresholds),
            reports,
            refreshing: self.refreshing.load(Ordering::SeqCst),
            last_refresh: *self.last_refresh.lock().unwrap(),
            settings: settings.view(),
            platform: std::env::consts::OS,
            active_filter,
            active_agy_account,
        }
    }

    /// Drop the cached context so the next refresh picks up new API keys.
    pub async fn reset_ctx(&self) {
        *self.ctx.lock().await = None;
    }
}

pub fn emit(app: &AppHandle) {
    let state = app.state::<AppState>();
    let snap = state.snapshot();
    tray::update(app, &snap);
    let _ = app.emit("snapshot", snap);
}

pub async fn refresh(app: AppHandle) {
    let state = app.state::<AppState>();
    let Ok(_guard) = state.refresh_lock.try_lock() else { return };
    refresh_locked(&app, &state).await;
}

/// Settings changes must be applied even when another refresh is in flight.
pub async fn refresh_after_settings(app: AppHandle) {
    let state = app.state::<AppState>();
    let _guard = state.refresh_lock.lock().await;
    refresh_locked(&app, &state).await;
}

async fn refresh_locked(app: &AppHandle, state: &AppState) {
    state.refreshing.store(true, Ordering::SeqCst);
    emit(app);

    let disabled = state.settings.lock().unwrap().disabled.clone();
    let ctx = {
        let mut guard = state.ctx.lock().await;
        if guard.is_none() {
            let keys: HashMap<_, _> = state.settings.lock().unwrap().api_keys.clone();
            *guard = Some(Ctx::new(keys).await);
        }
        guard.clone().unwrap()
    };

    let previous = state.cache.load();
    let reports = refresh_all(&ctx, &disabled, &previous).await;
    state.cache.update(&reports);
    let mut visible_reports = reports.clone();
    let (thresholds, notify, notify_restored, lang) = {
        let s = state.settings.lock().unwrap();
        apply_provider_visibility(&mut visible_reports, &s);
        (s.thresholds, s.notify, s.notify_restored, s.lang())
    };
    let alerts = state.tracker.lock().unwrap().evaluate(&visible_reports, &thresholds);

    *state.reports.lock().unwrap() = reports;
    *state.last_refresh.lock().unwrap() = Some(Utc::now());
    state.refreshing.store(false, Ordering::SeqCst);
    emit(app);

    if notify {
        for a in alerts {
            if a.kind == AlertKind::Restored && !notify_restored {
                continue;
            }
            let (title, body) = alert_text(lang, a.kind, a.provider.name(), &a.window, thresholds.warning, thresholds.critical);
            let _ = app.notification().builder().title(title).body(body).show();
        }
    }
}

fn alert_text(
    lang: Lang,
    kind: AlertKind,
    provider: &str,
    w: &quota_core::QuotaWindow,
    warn: f64,
    crit: f64,
) -> (String, String) {
    let name = match &w.account {
        Some(account) => format!("{} ({account})", window_name(w, lang)),
        None => window_name(w, lang),
    };
    let left = w.remaining_percent().round();
    let when = countdown_window(w, Utc::now(), lang);
    match (lang, kind) {
        (Lang::Zh, AlertKind::Warning) => (format!("{provider} 额度低于 {warn:.0}%"), format!("{name}剩余 {left}%，{when}")),
        (Lang::Zh, AlertKind::Critical) => (format!("{provider} 额度告急"), format!("{name}仅剩 {left}%（低于 {crit:.0}%），{when}")),
        (Lang::Zh, AlertKind::Restored) => (format!("{provider} 额度已恢复"), format!("{name}已重置，当前剩余 {left}%")),
        (Lang::En, AlertKind::Warning) => (format!("{provider} is below {warn:.0}%"), format!("{name}: {left}% left, {when}")),
        (Lang::En, AlertKind::Critical) => (format!("{provider} is almost out"), format!("{name}: {left}% left, {when}")),
        (Lang::En, AlertKind::Restored) => (format!("{provider} quota restored"), format!("{name} has reset: {left}% left")),
        (Lang::Ja, AlertKind::Warning) => (format!("{provider} の残量が {warn:.0}% を下回りました"), format!("{name} の残り {left}%。{when}")),
        (Lang::Ja, AlertKind::Critical) => (format!("{provider} の残量がわずかです"), format!("{name} は残り {left}%（{crit:.0}% 未満）。{when}")),
        (Lang::Ja, AlertKind::Restored) => (format!("{provider} の枠がリセットされました"), format!("{name} がリセットされ、残り {left}% です")),
        (Lang::Ko, AlertKind::Warning) => (format!("{provider} 잔여량이 {warn:.0}% 미만입니다"), format!("{name} 남음 {left}%. {when}")),
        (Lang::Ko, AlertKind::Critical) => (format!("{provider} 잔여량이 거의 없습니다"), format!("{name} 남음 {left}% ({crit:.0}% 미만). {when}")),
        (Lang::Ko, AlertKind::Restored) => (format!("{provider} 한도가 초기화되었습니다"), format!("{name} 초기화됨. 현재 {left}% 남음")),
    }
}

/// Periodic refresh plus an immediate one after the machine wakes (detected as a wall-clock jump).
pub fn spawn_scheduler(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        refresh(app.clone()).await;
        let tick = std::time::Duration::from_secs(15);
        let mut last_tick = Utc::now();
        loop {
            tokio::time::sleep(tick).await;
            let now = Utc::now();
            let woke = (now - last_tick).num_seconds() > 90;
            last_tick = now;
            let state = app.state::<AppState>();
            let interval = state.settings.lock().unwrap().refresh_secs as i64;
            let due = state.last_refresh.lock().unwrap().is_none_or(|t| (now - t).num_seconds() >= interval);
            if woke || due {
                refresh(app.clone()).await;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use quota_core::{QuotaWindow, Snapshot};

    #[test]
    fn current_settings_hide_reports_from_summary_and_alerts() {
        let mut settings = Settings::default();
        settings.disabled.insert(ProviderId::Codex);
        settings.hidden_agy_accounts.push("hide@example.com".into());

        let mut codex = ProviderReport::new(ProviderId::Codex, Status::Ok);
        let mut codex_snapshot = Snapshot::new(ProviderId::Codex, "oauth");
        codex_snapshot.windows.push(QuotaWindow::new("daily", Some(1440), 100.0));
        codex.snapshot = Some(codex_snapshot);

        let mut agy = ProviderReport::new(ProviderId::Agy, Status::Ok);
        let mut agy_snapshot = Snapshot::new(ProviderId::Agy, "oauth");
        agy_snapshot.windows.push(QuotaWindow::new("hidden", Some(300), 98.0).account("hide@example.com"));
        agy_snapshot.windows.push(QuotaWindow::new("visible", Some(300), 20.0).account("show@example.com"));
        agy.snapshot = Some(agy_snapshot);

        let mut reports = [codex, agy];
        apply_provider_visibility(&mut reports, &settings);
        assert_eq!(Overview::from_reports(&reports, &settings.thresholds).min_remaining, Some(80.0));
        assert!(AlertTracker::default().evaluate(&reports, &settings.thresholds).is_empty());
    }

    #[test]
    fn filter_hidden_agy_reports_removes_hidden_windows_and_accounts() {
        let mut snap = Snapshot::new(ProviderId::Agy, "antigravity_ls");
        snap.account = Some("a@example.com, b@example.com".to_string());
        snap.account_plans.insert("a@example.com".into(), "Google AI Ultra".into());
        snap.account_plans.insert("b@example.com".into(), "Google AI Pro".into());
        let mut w_a = QuotaWindow::new("a_gemini", Some(300), 10.0);
        w_a.account = Some("a@example.com".to_string());
        let mut w_b = QuotaWindow::new("b_gemini", Some(300), 20.0);
        w_b.account = Some("b@example.com".to_string());
        snap.windows.extend([w_a, w_b]);

        let mut report = ProviderReport::new(ProviderId::Agy, Status::Ok);
        report.snapshot = Some(snap);
        let mut reports = vec![report];

        filter_hidden_agy_reports(&mut reports, &["a@example.com".to_string()]);

        let filtered = reports[0].snapshot.as_ref().unwrap();
        assert_eq!(filtered.account.as_deref(), Some("b@example.com"));
        assert_eq!(filtered.windows.len(), 1);
        assert_eq!(filtered.account_plans.len(), 1);
        assert_eq!(filtered.plan.as_deref(), Some("Google AI Pro"));
        assert_eq!(filtered.windows[0].account.as_deref(), Some("b@example.com"));
        assert_eq!(first_visible_agy_account(&reports).as_deref(), Some("b@example.com"));
    }
}
