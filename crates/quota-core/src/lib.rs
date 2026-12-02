//! Reads AI coding tool quotas from logins that already exist on this machine.

pub mod alerts;
pub mod cache;
pub mod ctx;
pub mod error;
pub mod format;
pub mod icon;
pub mod model;
pub mod providers;
pub mod util;

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use futures::future::join_all;

pub use ctx::Ctx;
pub use error::FetchError;
pub use model::*;

/// Refreshes every enabled provider concurrently.
///
/// `previous` supplies the last good snapshot when a quota request fails.
pub async fn refresh_all(
    ctx: &Ctx,
    disabled: &HashSet<ProviderId>,
    previous: &HashMap<ProviderId, Snapshot>,
) -> Vec<ProviderReport> {
    let jobs = ProviderId::ALL.into_iter().map(|id| async move {
        if disabled.contains(&id) {
            return ProviderReport::new(id, Status::Disabled);
        }
        let result = tokio::time::timeout(Duration::from_secs(25), providers::fetch(id, ctx))
            .await
            .unwrap_or_else(|_| Err(FetchError::Network("timed out".into())));
        report_from(id, result, previous.get(&id))
    });
    join_all(jobs).await
}

pub fn report_from(id: ProviderId, result: Result<Snapshot, FetchError>, previous: Option<&Snapshot>) -> ProviderReport {
    match result {
        Ok(snap) => {
            let mut r = ProviderReport::new(id, Status::Ok);
            r.snapshot = Some(snap);
            r
        }
        Err(e) => {
            let keep_snapshot = matches!(e, FetchError::AuthExpired | FetchError::Network(_) | FetchError::Parse(_))
                || matches!(e, FetchError::Http { status: 401 | 403 | 429.., .. });
            let mut r = ProviderReport::new(id, Status::Issue);
            if let (true, Some(prev)) = (keep_snapshot, previous) {
                r.status = Status::Stale;
                r.snapshot = Some(prev.clone());
            }
            r.issue = Some(e.into_issue(id));
            r
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_errors_keep_previous_snapshot() {
        let prev = Snapshot::new(ProviderId::Claude, "oauth");
        let r = report_from(ProviderId::Claude, Err(FetchError::Network("offline".into())), Some(&prev));
        assert_eq!(r.status, Status::Stale);
        assert_eq!(r.snapshot.as_ref(), Some(&prev));

        let expired = Some(Issue::AuthExpired { command: Some("claude".into()) });
        for e in [
            FetchError::AuthExpired,
            FetchError::Http { status: 401, body: String::new() },
            FetchError::Http { status: 403, body: String::new() },
        ] {
            let r = report_from(ProviderId::Claude, Err(e), Some(&prev));
            assert_eq!(r.status, Status::Stale);
            assert_eq!(r.snapshot.as_ref(), Some(&prev));
            assert_eq!(r.issue, expired);
        }
        let r = report_from(ProviderId::Claude, Err(FetchError::AuthExpired), None);
        assert_eq!(r.status, Status::Issue);
        assert!(r.snapshot.is_none());
        assert_eq!(r.issue, expired);
    }

    #[test]
    fn not_detected_providers_are_hidden() {
        let r = report_from(ProviderId::Cursor, Err(FetchError::NotDetected), None);
        assert!(!r.visible());
        let o = Overview::from_reports(&[r], &Thresholds::default());
        assert_eq!(o.active_count, 0);
        assert!(o.level.is_none());
    }

    #[test]
    fn overview_picks_tightest_window_across_providers() {
        let mut a = Snapshot::new(ProviderId::Claude, "oauth");
        a.windows.push(QuotaWindow::new("five_hour", Some(300), 50.0));
        let mut b = Snapshot::new(ProviderId::Codex, "oauth");
        b.windows.push(QuotaWindow::new("primary", Some(10080), 85.0));
        let reports = vec![
            report_from(ProviderId::Claude, Ok(a), None),
            report_from(ProviderId::Codex, Ok(b), None),
            report_from(ProviderId::Agy, Err(FetchError::Network("x".into())), None),
        ];
        let o = Overview::from_reports(&reports, &Thresholds::default());
        assert_eq!(o.tightest_provider, Some(ProviderId::Codex));
        assert_eq!(o.min_remaining, Some(15.0));
        assert_eq!(o.level, Some(Level::Warning));
        assert!(o.has_issue);
        assert_eq!(o.active_count, 3);
    }

    #[test]
    fn overview_includes_exhausted_quotas_even_when_other_windows_are_available() {
        let mut codex = Snapshot::new(ProviderId::Codex, "oauth");
        codex.windows.push(QuotaWindow::new("exhausted", Some(300), 100.0));
        codex.windows.push(QuotaWindow::new("weekly", Some(10080), 35.0));
        let reports = [report_from(ProviderId::Codex, Ok(codex), None)];
        let overview = Overview::from_reports(&reports, &Thresholds::default());

        assert_eq!(overview.min_remaining, Some(0.0));
        assert_eq!(overview.level, Some(Level::Critical));
        assert_eq!(overview.tightest_window.unwrap().id, "exhausted");
    }

    #[test]
    fn tightest_for_account_skips_unallocated_models() {
        let mut s = Snapshot::new(ProviderId::Agy, "oauth");
        // Gemini Models 100%
        let mut w_flash = QuotaWindow::new("robin421_flash", Some(10080), 0.0).scope("Gemini 4 Neon · Hydrogen (robin421)");
        w_flash.account = Some("robin421@gmail.com".into());
        s.windows.push(w_flash);

        // Claude 24%
        let mut w_claude = QuotaWindow::new("robin421_claude", Some(10080), 76.0).scope("Claude & GPT (robin421)");
        w_claude.account = Some("robin421@gmail.com".into());
        s.windows.push(w_claude);

        // Gemini 4 Argon 0% (unallocated: resets_at is None)
        let mut w_argon = QuotaWindow::new("robin421_argon", Some(10080), 100.0).scope("Gemini 4 Argon (robin421)");
        w_argon.account = Some("robin421@gmail.com".into());
        s.windows.push(w_argon);

        let t = s.tightest_for_account("robin421@gmail.com").expect("found");
        assert_eq!(t.id, "robin421_claude", "should pick Claude 24%, not unallocated Argon 0%");
        assert_eq!(t.remaining_percent(), 24.0);
    }
}
