//! 🧾️ How the typed operations of native program instances settled, read off the result pages every exchange already
//! receives and acknowledges: the terminal page confirms an operation, the fault page refuses it.

use semio_framework::{Fault, FaultOrigin};
use semio_framework_value::{DslValue, FromValue};
use semio_renderer_wgpu_kernel_protocol::{TypedOperationResultPage, TypedOperationResultToken};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, OnceLock, PoisonError};


/// 🔢️ The renderer wire tags of the two settling lanes (`TypedOperationResultLane::renderer_tag`).
const TERMINAL_LANE: u8 = 10;
const FAULT_LANE: u8 = 11;

/// 🪣️ Untaken settlements one instance keeps; the oldest leaves first.
const SETTLEMENT_CAPACITY: usize = 64;

/// 🏁️ One operation's scoped outcome. A fault also represents cancellation or an unconfirmed outcome.
pub struct Settlement {
    pub token: TypedOperationResultToken,
    pub fault: Option<Fault>,
}

#[derive(Default)]
struct PendingSettlements {
    receipts: VecDeque<Settlement>,
    overflow: bool,
}

fn settlements() -> &'static Mutex<BTreeMap<u32, PendingSettlements>> {
    static SETTLEMENTS: OnceLock<Mutex<BTreeMap<u32, PendingSettlements>>> = OnceLock::new();
    SETTLEMENTS.get_or_init(Default::default)
}

fn read_json(bytes: &[u8]) -> Option<DslValue> {
    semio_framework_pack_json::parse_bytes(bytes, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .ok()
        .map(|value| semio_framework_pack_json::to_dsl_value(&value))
}

fn unconfirmed() -> Fault {
    Fault::new(FaultOrigin::Framework, "interactive-job.unconfirmed-terminal", "The operation's terminal result could not be confirmed")
}

fn terminal_fault(page: &TypedOperationResultPage) -> Option<Fault> {
    let cancelled = || Fault::new(FaultOrigin::Framework, "interactive-job.cancelled", "The operation was cancelled");
    match page.bytes() {
        b"typed-operation-complete" => return None,
        b"" => return Some(cancelled()),
        _ => {}
    }
    let Some(value) = read_json(page.bytes()) else { return Some(unconfirmed()) };
    let field = |key| value.get(key).and_then(DslValue::as_str);
    if value.get("version").and_then(DslValue::as_u64) != Some(1)
        || field("kind") != Some("terminal")
        || field("operationId").and_then(|id| id.parse().ok()) != Some(page.token.operation)
        || field("generation").and_then(|generation| generation.parse().ok()) != Some(page.token.generation)
    {
        return Some(unconfirmed());
    }
    match field("outcome") {
        Some("complete") => None,
        Some("cancelled") => Some(cancelled()),
        Some("fault") => Some(Fault::new(FaultOrigin::Framework, "interactive-job.publication-refused", "The operation was refused during publication")),
        _ => Some(unconfirmed()),
    }
}

/// 👀️ Keeps terminal results from foreground or background pages addressed to this instance.
/// 🎯 Accepts only pages the native settlement observer can account for under this owner.
pub fn accepts(instance: u32, pages: &[TypedOperationResultPage]) -> bool {
    pages.iter().all(|page| page.token.receiver == instance && matches!(page.lane, TERMINAL_LANE | FAULT_LANE))
}

pub fn observe(instance: u32, pages: &[TypedOperationResultPage]) { observe_inner(instance, pages, false); }

/// 🛰️ Observes pool publications whose terminal custody has already been settled.
pub fn observe_background(instance: u32, pages: &[TypedOperationResultPage]) { observe_inner(instance, pages, true); }

fn observe_inner(instance: u32, pages: &[TypedOperationResultPage], settled: bool) {
    let mut all = settlements().lock().unwrap_or_else(PoisonError::into_inner);
    for page in pages.iter().filter(|page| page.token.receiver == instance) {
        if !settled && matches!(page.lane, 9 | TERMINAL_LANE | FAULT_LANE) { semio_renderer_wgpu_kernel_pool::observe_operation_terminal(instance, page.token.operation, page.token.generation); }
        let fault = match page.lane {
            TERMINAL_LANE => terminal_fault(page),
            FAULT_LANE => Some(read_json(page.bytes()).and_then(|value| Fault::from_value(value).ok()).unwrap_or_else(unconfirmed)),
            _ => continue,
        };
        let pending = all.entry(instance).or_default();
        if pending.receipts.len() == SETTLEMENT_CAPACITY {
            pending.receipts.pop_front();
            pending.overflow = true;
        }
        pending.receipts.push_back(Settlement { token: page.token, fault });
    }
}

/// 🧹️ Records lost pages from an owner-scoped background resync.
pub fn resync(instance: u32) {
    semio_renderer_wgpu_kernel_pool::refuse_operation_custody(instance);
    settlements().lock().unwrap_or_else(PoisonError::into_inner).entry(instance).or_default().overflow = true;
}

/// 📤️ Drains one owner's settlements in order and reports any missing pages.
pub fn take(instance: u32) -> (Vec<Settlement>, bool) {
    let pending = settlements().lock().unwrap_or_else(PoisonError::into_inner).remove(&instance).unwrap_or_default();
    (Vec::from(pending.receipts), pending.overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_pages_preserve_the_owner_token_and_never_treat_cancellation_as_success() {
        let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️fixture.json")).unwrap();
        let owner = fixture[0]["receiver"].as_u64().unwrap() as u32;
        let pages: Vec<_> = fixture.iter().map(|row| {
            let number = |name| row[name].as_u64().unwrap();
            let token = TypedOperationResultToken {
                receiver: number("receiver") as u32,
                operation: number("operation"),
                generation: number("generation"),
                sequence: number("sequence") as u32,
                attempt: number("attempt") as u8,
            };
            TypedOperationResultPage::try_copy_from(token, number("lane") as u8, row["body"].as_str().unwrap().as_bytes()).unwrap()
        }).collect();
        assert!(accepts(owner, &pages[..pages.len() - 1]));
        assert!(!accepts(owner, &pages));
        observe(owner, &pages);
        let (settled, overflow) = take(owner);
        assert!(!overflow);
        assert_eq!(settled.len(), pages.len() - 1);
        assert!(take(pages.last().unwrap().token.receiver).0.is_empty());
        for ((settlement, page), row) in settled.into_iter().zip(&pages).zip(&fixture) {
            assert_eq!(settlement.token, page.token);
            let actual = match settlement.fault.as_ref().map(|fault| fault.code.0.as_str()) {
                None => "succeeded",
                Some("interactive-job.cancelled") => "cancelled",
                Some("interactive-job.publication-refused") => "faulted",
                Some("interactive-job.unconfirmed-terminal") => "unconfirmed",
                Some(code) => panic!("unexpected fault {code}"),
            };
            assert_eq!(Some(actual), row["status"].as_str());
        }
    }

    #[test]
    fn dropped_pages_raise_a_single_owner_scoped_overflow() {
        let owner = 703;
        for operation in 0..=SETTLEMENT_CAPACITY as u64 {
            let token = TypedOperationResultToken { receiver: owner, operation, generation: 1, sequence: 0, attempt: 1 };
            let page = TypedOperationResultPage::try_copy_from(token, TERMINAL_LANE, b"typed-operation-complete").unwrap();
            observe(owner, &[page]);
        }
        let (receipts, overflow) = take(owner);
        assert!(overflow);
        assert_eq!(receipts.len(), SETTLEMENT_CAPACITY);
        assert_eq!(receipts[0].token.operation, 1);
        assert!(!take(owner).1);
        resync(owner);
        assert!(!take(owner + 1).1);
        assert!(take(owner).1);
    }
}
