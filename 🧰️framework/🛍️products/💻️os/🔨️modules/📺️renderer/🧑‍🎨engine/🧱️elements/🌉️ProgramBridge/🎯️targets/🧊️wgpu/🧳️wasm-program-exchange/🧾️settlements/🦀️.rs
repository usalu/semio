//! 🧾️ How the typed operations of native program instances settled, read off the result pages every exchange already
//! receives and acknowledges: the terminal page confirms an operation, the fault page refuses it.

use semio_renderer_wgpu_kernel_protocol::ExchangeOutcome;
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, OnceLock, PoisonError};

/// 🔢️ The renderer wire tags of the two settling lanes (`TypedOperationResultLane::renderer_tag`).
const TERMINAL_LANE: u8 = 10;
const FAULT_LANE: u8 = 11;

/// 🪣️ Untaken settlements one instance keeps; the oldest leaves first.
const SETTLEMENT_CAPACITY: usize = 64;

/// 🏁️ One operation's end: `None` landed, `Some` refused with the program's fault.
pub type Settlement = (u64, Option<semio_framework::Fault>);

fn settlements() -> &'static Mutex<BTreeMap<u32, VecDeque<Settlement>>> {
    static SETTLEMENTS: OnceLock<Mutex<BTreeMap<u32, VecDeque<Settlement>>>> = OnceLock::new();
    SETTLEMENTS.get_or_init(Default::default)
}

fn fault_of(bytes: &[u8]) -> semio_framework::Fault {
    let value: serde_json::Value = serde_json::from_slice(bytes).unwrap_or_default();
    let code = value["code"].as_str().filter(|code| !code.is_empty()).unwrap_or("interactive-job.undecodable-fault");
    let origin = match value["origin"].as_str() {
        Some("app") => semio_framework::FaultOrigin::App,
        Some("plugin") => semio_framework::FaultOrigin::Plugin,
        _ => semio_framework::FaultOrigin::Framework,
    };
    semio_framework::Fault::new(origin, semio_framework::FaultCode::new(code), value["message"].as_str().unwrap_or(code))
}

/// 👀️ Keeps the settlements of one exchange's result pages.
pub fn observe(instance: u32, outcome: &ExchangeOutcome) {
    let mut all = settlements().lock().unwrap_or_else(PoisonError::into_inner);
    for page in &outcome.typed_results {
        let fault = match page.lane {
            TERMINAL_LANE => None,
            FAULT_LANE => Some(fault_of(page.bytes())),
            _ => continue,
        };
        let queue = all.entry(instance).or_default();
        if queue.len() == SETTLEMENT_CAPACITY {
            queue.pop_front();
        }
        queue.push_back((page.token.operation, fault));
    }
}

/// 📤️ Drains the settlements of one instance in arrival order.
pub fn take(instance: u32) -> Vec<Settlement> {
    settlements().lock().unwrap_or_else(PoisonError::into_inner).remove(&instance).map(Vec::from).unwrap_or_default()
}
