use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderId {
    Codex,
    Claude,
    #[serde(alias = "gemini")]
    Agy,
    Grok,
    Copilot,
    Opencode,
    Cursor,
    Jetbrains,
    Codebuff,
    Workbuddy,
    Kiro,
    Commandcode,
    Openrouter,
    Deepseek,
    Moonshot,
    Zai,
    Minimax,
    Volcengine,
    Bailian,
    Qianfan,
    Qoder,
}

/// How a provider authenticates: reusing a local CLI/app login, or an API key the user supplies.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum AuthKind {
    Local,
    ApiKey,
}

impl ProviderId {
    pub const ALL: [ProviderId; 21] = [
        ProviderId::Codex,
        ProviderId::Claude,
        ProviderId::Agy,
        ProviderId::Grok,
        ProviderId::Copilot,
        ProviderId::Opencode,
        ProviderId::Cursor,
        ProviderId::Jetbrains,
        ProviderId::Codebuff,
        ProviderId::Workbuddy,
        ProviderId::Kiro,
        ProviderId::Commandcode,
        ProviderId::Openrouter,
        ProviderId::Deepseek,
        ProviderId::Moonshot,
        ProviderId::Zai,
        ProviderId::Minimax,
        ProviderId::Volcengine,
        ProviderId::Bailian,
        ProviderId::Qianfan,
        ProviderId::Qoder,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            ProviderId::Codex => "codex",
            ProviderId::Claude => "claude",
            ProviderId::Agy => "agy",
            ProviderId::Grok => "grok",
            ProviderId::Copilot => "copilot",
            ProviderId::Opencode => "opencode",
            ProviderId::Cursor => "cursor",
            ProviderId::Jetbrains => "jetbrains",
            ProviderId::Codebuff => "codebuff",
            ProviderId::Workbuddy => "workbuddy",
            ProviderId::Kiro => "kiro",
            ProviderId::Commandcode => "commandcode",
            ProviderId::Openrouter => "openrouter",
            ProviderId::Deepseek => "deepseek",
            ProviderId::Moonshot => "moonshot",
            ProviderId::Zai => "zai",
            ProviderId::Minimax => "minimax",
            ProviderId::Volcengine => "volcengine",
            ProviderId::Bailian => "bailian",
            ProviderId::Qianfan => "qianfan",
            ProviderId::Qoder => "qoder",
        }
    }

    pub fn from_slug(s: &str) -> Option<Self> {
        if s == "gemini" {
            return Some(ProviderId::Agy);
        }
        Self::ALL.into_iter().find(|p| p.slug() == s)
    }

    pub fn name(self) -> &'static str {
        match self {
            ProviderId::Codex => "Codex",
            ProviderId::Claude => "Claude Code",
            ProviderId::Agy => "Antigravity",
            ProviderId::Grok => "Grok",
            ProviderId::Copilot => "GitHub Copilot",
            ProviderId::Opencode => "OpenCode Go",
            ProviderId::Cursor => "Cursor",
            ProviderId::Jetbrains => "JetBrains AI",
            ProviderId::Codebuff => "Codebuff",
            ProviderId::Workbuddy => "WorkBuddy",
            ProviderId::Kiro => "Kiro",
            ProviderId::Commandcode => "Command Code",
            ProviderId::Openrouter => "OpenRouter",
            ProviderId::Deepseek => "DeepSeek",
            ProviderId::Moonshot => "Moonshot / Kimi",
            ProviderId::Zai => "Z.ai / GLM",
            ProviderId::Minimax => "MiniMax",
            ProviderId::Volcengine => "Doubao / Ark",
            ProviderId::Bailian => "Bailian / Qwen",
            ProviderId::Qianfan => "Qianfan",
            ProviderId::Qoder => "Qoder",
        }
    }

    pub fn auth(self) -> AuthKind {
        match self {
            ProviderId::Openrouter
            | ProviderId::Deepseek
            | ProviderId::Moonshot
            | ProviderId::Zai
            | ProviderId::Minimax
            | ProviderId::Volcengine
            | ProviderId::Bailian
            | ProviderId::Qianfan
            | ProviderId::Qoder => AuthKind::ApiKey,
            _ => AuthKind::Local,
        }
    }

    /// Providers whose upstream endpoints are undocumented and shift more often.
    pub fn beta(self) -> bool {
        matches!(
            self,
            ProviderId::Cursor | ProviderId::Jetbrains | ProviderId::Codebuff | ProviderId::Opencode
        )
    }

    /// Command the user runs to (re)authenticate the underlying tool.
    pub fn login_command(self) -> Option<&'static str> {
        match self {
            ProviderId::Codex => Some("codex login"),
            ProviderId::Claude => Some("claude"),
            ProviderId::Agy => Some("agy"),
            ProviderId::Grok => Some("grok"),
            ProviderId::Copilot => Some("gh auth login"),
            ProviderId::Opencode => Some("opencode auth login"),
            ProviderId::Codebuff => Some("codebuff login"),
            ProviderId::Kiro => Some("kiro-cli login"),
            ProviderId::Commandcode => Some("commandcode login"),
            _ => None,
        }
    }

    /// Environment variables checked for an API key when none is configured.
    pub fn env_keys(self) -> &'static [&'static str] {
        match self {
            ProviderId::Agy => &["ANTIGRAVITY_API_KEY", "GEMINI_API_KEY"],
            ProviderId::Grok => &["GROK_API_KEY", "XAI_API_KEY"],
            ProviderId::Openrouter => &["OPENROUTER_API_KEY"],
            ProviderId::Deepseek => &["DEEPSEEK_API_KEY"],
            ProviderId::Moonshot => &["MOONSHOT_API_KEY", "KIMI_API_KEY"],
            ProviderId::Zai => &["Z_AI_API_KEY", "ZAI_API_KEY", "ZHIPUAI_API_KEY", "GLM_API_KEY"],
            ProviderId::Minimax => &["MINIMAX_API_KEY"],
            ProviderId::Codebuff => &["CODEBUFF_API_KEY"],
            ProviderId::Opencode => &["OPENCODE_API_KEY"],
            ProviderId::Volcengine => &["VOLC_ACCESSKEY", "ARK_API_KEY"],
            ProviderId::Bailian => &["ALIBABA_CLOUD_ACCESS_KEY_ID", "DASHSCOPE_API_KEY"],
            ProviderId::Qianfan => &["QIANFAN_COOKIE", "QIANFAN_TOKEN"],
            ProviderId::Qoder => &["QODER_TOKEN", "QODER_COOKIE"],
            _ => &[],
        }
    }

    pub fn dashboard_url(self) -> &'static str {
        match self {
            ProviderId::Codex => "https://chatgpt.com/codex/settings/usage",
            ProviderId::Claude => "https://claude.ai/settings/usage",
            ProviderId::Agy => "https://antigravity.google/",
            ProviderId::Grok => "https://grok.com/",
            ProviderId::Copilot => "https://github.com/settings/copilot",
            ProviderId::Opencode => "https://opencode.ai/auth",
            ProviderId::Cursor => "https://cursor.com/dashboard?tab=usage",
            ProviderId::Jetbrains => "https://account.jetbrains.com/licenses",
            ProviderId::Codebuff => "https://www.codebuff.com/usage",
            ProviderId::Workbuddy => "https://www.workbuddy.cn/profile/usage",
            ProviderId::Kiro => "https://app.kiro.dev/account/usage",
            ProviderId::Commandcode => "https://commandcode.ai/",
            ProviderId::Openrouter => "https://openrouter.ai/settings/credits",
            ProviderId::Deepseek => "https://platform.deepseek.com/usage",
            ProviderId::Moonshot => "https://platform.moonshot.ai/console/account",
            ProviderId::Zai => "https://z.ai/manage-apikey/coding-plan/personal/my-plan",
            ProviderId::Minimax => "https://platform.minimax.io/user-center/payment/coding-plan",
            ProviderId::Volcengine => "https://console.volcengine.com/ark",
            ProviderId::Bailian => "https://bailian.console.aliyun.com/",
            ProviderId::Qianfan => "https://console.bce.baidu.com/qianfan",
            ProviderId::Qoder => "https://qoder.com/",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum WindowKind {
    Session,
    Daily,
    Weekly,
    Monthly,
    Other,
}

impl WindowKind {
    pub fn from_minutes(mins: Option<u32>) -> Self {
        match mins {
            Some(m) if m <= 12 * 60 => WindowKind::Session,
            Some(m) if m <= 36 * 60 => WindowKind::Daily,
            Some(m) if m <= 8 * 24 * 60 => WindowKind::Weekly,
            Some(m) if m <= 32 * 24 * 60 => WindowKind::Monthly,
            _ => WindowKind::Other,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct QuotaWindow {
    pub id: String,
    pub kind: WindowKind,
    pub window_mins: Option<u32>,
    /// Model or feature the window is scoped to ("Opus", "gemini-2.5-pro", "Premium requests").
    pub scope: Option<String>,
    pub used_percent: f64,
    pub resets_at: Option<DateTime<Utc>>,
    pub used: Option<f64>,
    pub limit: Option<f64>,
    /// Unit of `used` / `limit` ("requests", "USD", "credits").
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

impl QuotaWindow {
    pub fn new(id: impl Into<String>, window_mins: Option<u32>, used_percent: f64) -> Self {
        Self {
            id: id.into(),
            kind: WindowKind::from_minutes(window_mins),
            window_mins,
            scope: None,
            used_percent: clamp_pct(used_percent),
            resets_at: None,
            used: None,
            limit: None,
            unit: None,
            account: None,
        }
    }

    pub fn kind(mut self, kind: WindowKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
        self
    }

    pub fn account(mut self, account: impl Into<String>) -> Self {
        self.account = Some(account.into());
        self
    }

    pub fn resets_at(mut self, at: Option<DateTime<Utc>>) -> Self {
        self.resets_at = at;
        self
    }

    pub fn amounts(mut self, used: f64, limit: f64, unit: impl Into<String>) -> Self {
        self.used = Some(used);
        self.limit = Some(limit);
        self.unit = Some(unit.into());
        self
    }

    pub fn remaining_percent(&self) -> f64 {
        clamp_pct(100.0 - self.used_percent)
    }

    pub fn level(&self, t: &Thresholds) -> Level {
        let rem = self.remaining_percent();
        if rem < t.critical {
            Level::Critical
        } else if rem < t.warning {
            Level::Warning
        } else {
            Level::Normal
        }
    }
}

pub fn clamp_pct(v: f64) -> f64 {
    if v.is_nan() {
        0.0
    } else {
        v.clamp(0.0, 100.0)
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Balance {
    pub id: String,
    pub amount: f64,
    pub currency: String,
    /// Optional total the balance counts down from (prepaid credits, spend cap).
    pub total: Option<f64>,
    #[serde(default)]
    pub unlimited: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Snapshot {
    pub provider: ProviderId,
    pub account: Option<String>,
    pub plan: Option<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub account_plans: std::collections::BTreeMap<String, String>,
    pub windows: Vec<QuotaWindow>,
    pub balances: Vec<Balance>,
    /// Which data path produced this snapshot ("oauth", "app-server", "api", "local").
    pub source: String,
    pub updated_at: DateTime<Utc>,
}

impl Snapshot {
    pub fn new(provider: ProviderId, source: &str) -> Self {
        Self {
            provider,
            account: None,
            plan: None,
            account_plans: Default::default(),
            windows: Vec::new(),
            balances: Vec::new(),
            source: source.to_string(),
            updated_at: Utc::now(),
        }
    }

    /// The window with the least headroom left (the bottleneck window).
    pub fn tightest(&self) -> Option<&QuotaWindow> {
        let all: Vec<_> = self.windows.iter().collect();
        let allocated: Vec<_> = all.iter().filter(|w| !is_unallocated(w)).copied().collect();
        let pool = if allocated.is_empty() { &all } else { &allocated };

        let positive: Vec<_> = pool.iter().filter(|w| w.remaining_percent() > 0.0).copied().collect();
        if !positive.is_empty() {
            return positive.into_iter().min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent()));
        }

        pool.iter().min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent())).copied()
    }

    /// The bottleneck window for a specific scope or model (e.g. "Gemini 3.8 Flash", "Argon 4").
    pub fn tightest_for_scope(&self, keyword: &str) -> Option<&QuotaWindow> {
        let matched: Vec<_> = self.windows
            .iter()
            .filter(|w| w.scope.as_deref().is_some_and(|s| s.contains(keyword)))
            .collect();

        let allocated: Vec<_> = matched.iter().filter(|w| !is_unallocated(w)).copied().collect();
        let pool = if allocated.is_empty() { &matched } else { &allocated };

        let positive: Vec<_> = pool.iter().filter(|w| w.remaining_percent() > 0.0).copied().collect();
        if !positive.is_empty() {
            return positive.into_iter().min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent()));
        }

        pool.iter().min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent())).copied()
    }

    /// The bottleneck window for a specific account.
    pub fn tightest_for_account(&self, account: &str) -> Option<&QuotaWindow> {
        let legacy_suffix = format!(" ({})", account.split('@').next().unwrap_or(account));
        let acc_windows: Vec<_> = self.windows
            .iter()
            .filter(|w| {
                w.account.as_deref().map_or_else(
                    || w.scope.as_deref().is_some_and(|s| s.ends_with(&legacy_suffix)),
                    |a| a == account,
                )
            })
            .collect();

        let allocated: Vec<_> = acc_windows.iter().filter(|w| !is_unallocated(w)).copied().collect();
        let pool = if allocated.is_empty() { &acc_windows } else { &allocated };

        let positive: Vec<_> = pool.iter().filter(|w| w.remaining_percent() > 0.0).copied().collect();
        if !positive.is_empty() {
            return positive.into_iter().min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent()));
        }

        pool.iter().min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent())).copied()
    }

    /// The bottleneck window for a specific account and scope keyword.
    pub fn tightest_for_account_and_scope(&self, account: &str, keyword: &str) -> Option<&QuotaWindow> {
        let legacy_suffix = format!(" ({})", account.split('@').next().unwrap_or(account));
        let acc_windows: Vec<_> = self.windows
            .iter()
            .filter(|w| {
                let matches_acc = w.account.as_deref().map_or_else(
                    || w.scope.as_deref().is_some_and(|s| s.ends_with(&legacy_suffix)),
                    |a| a == account,
                );
                let matches_kw = keyword.is_empty() || w.scope.as_deref().is_some_and(|s| s.contains(keyword));
                matches_acc && matches_kw
            })
            .collect();

        let allocated: Vec<_> = acc_windows.iter().filter(|w| !is_unallocated(w)).copied().collect();
        let pool = if allocated.is_empty() { &acc_windows } else { &allocated };

        let positive: Vec<_> = pool.iter().filter(|w| w.remaining_percent() > 0.0).copied().collect();
        if !positive.is_empty() {
            return positive.into_iter().min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent()));
        }

        pool.iter().min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent())).copied()
    }
}

pub fn is_unallocated(w: &QuotaWindow) -> bool {
    w.remaining_percent() <= 0.0 && w.resets_at.is_none()
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Normal,
    Warning,
    Critical,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Thresholds {
    /// Remaining percent below which a window is a warning.
    pub warning: f64,
    /// Remaining percent below which a window is critical.
    pub critical: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Self { warning: 20.0, critical: 10.0 }
    }
}

/// Why a provider has no fresh data.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Issue {
    NotDetected,
    NotInstalled,
    NotLoggedIn { command: Option<String> },
    AuthExpired { command: Option<String> },
    MissingKey,
    Unsupported { reason: String },
    Error { message: String },
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Ok,
    /// Last good snapshot is shown, but the latest refresh failed.
    Stale,
    Issue,
    Loading,
    Disabled,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct ProviderReport {
    pub id: ProviderId,
    pub name: String,
    pub auth: AuthKind,
    pub beta: bool,
    pub status: Status,
    pub snapshot: Option<Snapshot>,
    pub issue: Option<Issue>,
    pub dashboard_url: String,
    pub checked_at: DateTime<Utc>,
}

impl ProviderReport {
    pub fn new(id: ProviderId, status: Status) -> Self {
        Self {
            id,
            name: id.name().to_string(),
            auth: id.auth(),
            beta: id.beta(),
            status,
            snapshot: None,
            issue: None,
            dashboard_url: id.dashboard_url().to_string(),
            checked_at: Utc::now(),
        }
    }

    pub fn level(&self, t: &Thresholds) -> Option<Level> {
        let snap = self.snapshot.as_ref()?;
        snap.windows.iter().map(|w| w.level(t)).max()
    }

    /// Whether this provider should appear in the main panel.
    pub fn visible(&self) -> bool {
        let hidden_issue = match &self.issue {
            Some(Issue::NotDetected | Issue::MissingKey) => true,
            Some(Issue::Unsupported { reason }) => reason == "no_subscription",
            _ => false,
        };
        !matches!(self.status, Status::Disabled) && !hidden_issue
    }
}

/// Aggregate used by the tray icon: the single most constrained window across providers.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Overview {
    pub level: Option<Level>,
    pub min_remaining: Option<f64>,
    pub tightest_provider: Option<ProviderId>,
    pub tightest_window: Option<QuotaWindow>,
    pub has_issue: bool,
    pub any_loading: bool,
    pub active_count: usize,
}

impl Overview {
    pub fn from_reports(reports: &[ProviderReport], t: &Thresholds) -> Self {
        let mut has_issue = false;
        let mut any_loading = false;
        let mut active_count = 0;

        // Group into usable model/provider scopes and overall bottleneck windows
        let mut usable_windows: Vec<(ProviderId, &QuotaWindow)> = Vec::new();
        let mut all_bottlenecks: Vec<(ProviderId, &QuotaWindow)> = Vec::new();

        for r in reports.iter().filter(|r| r.visible()) {
            active_count += 1;
            match r.status {
                Status::Stale | Status::Issue => has_issue = true,
                Status::Loading => any_loading = true,
                _ => {}
            }

            if let Some(s) = r.snapshot.as_ref() {
                // If a snapshot has multiple distinct scopes (e.g. Antigravity with Gemini Flash, Argon 4, Claude):
                // evaluate the bottleneck for each model/scope independently.
                let scopes: std::collections::HashSet<_> = s.windows.iter()
                    .map(|w| (w.account.as_deref(), w.scope.as_deref()))
                    .collect();
                if scopes.len() > 1 {
                    for (account, scope) in scopes {
                        if let Some(w) = s.windows.iter()
                            .filter(|w| w.account.as_deref() == account && w.scope.as_deref() == scope)
                            .filter(|w| !is_unallocated(w))
                            .min_by(|a, b| a.remaining_percent().total_cmp(&b.remaining_percent()))
                        {
                            all_bottlenecks.push((r.id, w));
                            if w.remaining_percent() > 0.0 {
                                usable_windows.push((r.id, w));
                            }
                        }
                    }
                } else if let Some(w) = s.tightest() {
                    if !is_unallocated(w) {
                        all_bottlenecks.push((r.id, w));
                        if w.remaining_percent() > 0.0 {
                            usable_windows.push((r.id, w));
                        }
                    }
                }
            }
        }

        let has_usable = !usable_windows.is_empty();
        let best = if has_usable {
            // Pick the tightest among usable windows
            usable_windows.into_iter().min_by(|(_, a), (_, b)| a.remaining_percent().total_cmp(&b.remaining_percent()))
        } else {
            // Pick the tightest overall (which are 0% or empty)
            all_bottlenecks.into_iter().min_by(|(_, a), (_, b)| a.remaining_percent().total_cmp(&b.remaining_percent()))
        };

        let level = match best {
            Some((_, w)) => {
                if has_usable {
                    let lvl = w.level(t);
                    // As long as there is quota available somewhere, top bar should show Normal (or Warning), never Critical (red).
                    if lvl == Level::Critical {
                        Some(Level::Warning)
                    } else {
                        Some(lvl)
                    }
                } else {
                    Some(Level::Critical)
                }
            }
            None => None,
        };

        Self {
            level,
            min_remaining: best.map(|(_, w)| w.remaining_percent()),
            tightest_provider: best.map(|(p, _)| p),
            tightest_window: best.map(|(_, w)| w.clone()),
            has_issue,
            any_loading,
            active_count,
        }
    }
}
