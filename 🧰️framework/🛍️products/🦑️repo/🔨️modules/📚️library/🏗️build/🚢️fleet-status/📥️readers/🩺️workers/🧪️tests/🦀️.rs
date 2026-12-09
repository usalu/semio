//! 🧪️ The live facts of the fleet store readers, dumped for the comparison with the TypeScript twin (`SEMIO_FLEET_DUMP=<directory>`).

use super::{collect, Base};
use std::sync::Arc;
use std::time::Duration;

#[test]
#[ignore = "reads the live fleet store; run with SEMIO_FLEET_DUMP and SEMIO_FLEET_DUMP_ROOT"]
fn dump_the_live_facts() {
    let (Ok(directory), Ok(root)) = (std::env::var("SEMIO_FLEET_DUMP"), std::env::var("SEMIO_FLEET_DUMP_ROOT")) else { return };
    let now = std::env::var("ORACLE_NOW").ok().and_then(|value| value.parse().ok()).unwrap_or_else(|| semio_framework_agent_sessions::now());
    let base = Base { root: root.into(), language: "en".into(), now, origin: None, worker_origin: None, environment: Arc::new(std::env::vars().collect()), cancelled: Arc::default() };
    for id in ["workers", "memory", "rates"] {
        let facts = collect(&base, Some(&[id]), false, Duration::from_secs(std::env::var("SEMIO_FLEET_DUMP_SECONDS").ok().and_then(|value| value.parse().ok()).unwrap_or(5)));
        std::fs::write(format!("{directory}/readers-c-{id}-rs.json"), facts.pretty() + "\n").expect("dump");
        eprintln!("{id}: {}", facts.get("sources").map(|sources| sources.compact()).unwrap_or_default());
    }
}
