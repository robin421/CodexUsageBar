//! `usagebar [--json] [--all] [--en|--ja|--ko]` — print quotas for every provider logged in on this machine.

use std::collections::{HashMap, HashSet};

use chrono::Utc;
use quota_core::format::{countdown_window, window_name, Lang};
use quota_core::{refresh_all, Ctx, Issue, ProviderId, Status};

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let lang = if has("--ja") {
        Lang::Ja
    } else if has("--ko") {
        Lang::Ko
    } else if has("--en") {
        Lang::En
    } else {
        Lang::Zh
    };

    let ctx = Ctx::new(HashMap::new()).await;
    let reports = refresh_all(&ctx, &HashSet::new(), &HashMap::new()).await;

    if has("--json") {
        println!("{}", serde_json::to_string_pretty(&reports).unwrap());
        return;
    }
    let now = Utc::now();
    for r in reports.iter().filter(|r| has("--all") || r.visible()) {
        let plan = if r.id == ProviderId::Agy {
            ""
        } else {
            r.snapshot.as_ref().and_then(|s| s.plan.as_deref()).unwrap_or("")
        };
        println!("\n{}  {}", r.name, plan);
        if let Some(s) = &r.snapshot {
            let mut last_account = None;
            for w in &s.windows {
                if r.id == ProviderId::Agy && w.account.as_deref() != last_account {
                    last_account = w.account.as_deref();
                    if let Some(account) = last_account {
                        let plan = s.account_plans.get(account).map_or("", String::as_str);
                        println!("  {account}  {plan}");
                    }
                }
                println!(
                    "  {:<28} {:>5.1}% left   {}",
                    window_name(w, lang),
                    w.remaining_percent(),
                    countdown_window(w, now, lang)
                );
            }
            for b in &s.balances {
                println!("  {:<28} {:.2} {}", b.id, b.amount, b.currency);
            }
        }
        if r.status != Status::Ok {
            match &r.issue {
                Some(Issue::Error { message }) => println!("  ! {message}"),
                Some(i) => println!("  ! {i:?}"),
                None => {}
            }
        }
    }
}
