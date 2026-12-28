//! 🔁️ The native shell's finished actions: each is sent and, while the document overtook its publication, sent again
//! unchanged before anything else; one that settles later is held in the shared [`rerun`] ledger.

use super::*;
use rerun::{RerunLedger, Verdict};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock, PoisonError};

#[path = "../../../🔁️rerun/🦀️.rs"]
pub mod rerun;

/// 📨️ Exactly what was sent, so a rerun is identical.
#[derive(Clone)]
struct SentInvocation {
    command: bool,
    json: String,
    view_state: ViewModel,
}

#[derive(Default)]
struct InstanceActions {
    ledger: RerunLedger<SentInvocation, (u64, u64)>,
    lost: usize,
}

type InstanceKey = (String, u32);

const RECEIPT_CAPACITY: usize = 64;

/// 🧾️ The terminal result of one owner-scoped operation generation.
#[derive(Clone, Debug)]
pub struct LandedReceipt {
    pub operation: u64,
    pub generation: u64,
    pub fault: Option<semio_framework::Fault>,
}

/// 📬️ An overflow requires the consumer to refuse any unresolved operations for this owner.
#[derive(Default)]
pub struct LandedReceiptBatch {
    pub receipts: Vec<LandedReceipt>,
    pub overflow: bool,
}

#[derive(Default)]
struct ReceiptQueue(LandedReceiptBatch);

impl ReceiptQueue {
    fn push(&mut self, receipt: LandedReceipt) {
        if self.0.receipts.len() == RECEIPT_CAPACITY {
            self.0.receipts.clear();
            self.0.overflow = true;
        }
        self.0.receipts.push(receipt);
    }

    fn take(&mut self) -> LandedReceiptBatch { std::mem::take(&mut self.0) }
}

fn receipts() -> &'static Mutex<BTreeMap<InstanceKey, ReceiptQueue>> {
    static RECEIPTS: OnceLock<Mutex<BTreeMap<InstanceKey, ReceiptQueue>>> = OnceLock::new();
    RECEIPTS.get_or_init(Default::default)
}

fn actions() -> &'static Mutex<BTreeMap<InstanceKey, InstanceActions>> {
    static ACTIONS: OnceLock<Mutex<BTreeMap<InstanceKey, InstanceActions>>> = OnceLock::new();
    ACTIONS.get_or_init(Default::default)
}

fn verb(json: &str) -> String {
    let value: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    value["address"]["actionId"].as_str().or_else(|| value["address"]["commandId"].as_str()).unwrap_or_default().to_string()
}

fn refusal(fault: semio_framework::Fault) -> ProgramFault {
    let mut refusal = ProgramFault::from(format!("{}: {}", fault.code.0, fault.message));
    refusal.fault = Some(fault);
    refusal
}

fn unapplied() -> ProgramFault {
    refusal(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new(rerun::STALE_FAULT_CODE), "the document changed before the action was confirmed"))
}

#[cfg(not(target_arch = "wasm32"))]
fn take_settlements(instance: u32) -> (Vec<((u64, u64), Option<semio_framework::Fault>)>, bool) {
    let (settled, overflow) = semio_renderer_wgpu_program_exchange::native_settlements::take(instance);
    (settled.into_iter().map(|settlement| ((settlement.token.operation, settlement.token.generation), settlement.fault)).collect(), overflow)
}


impl ProgramBridgeEntry {
    fn take_landed_settlements(&self, instance: u32) -> Vec<((u64, u64), Option<semio_framework::Fault>)> {
        #[cfg(target_arch = "wasm32")]
        let (settled, overflow) = self.take_js_settlements(instance);
        #[cfg(not(target_arch = "wasm32"))]
        let (settled, overflow) = take_settlements(instance);
        if !settled.is_empty() || overflow {
            let mut all = receipts().lock().unwrap_or_else(PoisonError::into_inner);
            let queue = all.entry((self.plugin_id.clone(), instance)).or_default();
            queue.0.overflow |= overflow;
            for ((operation, generation), fault) in &settled {
                queue.push(LandedReceipt { operation: *operation, generation: *generation, fault: fault.clone() });
            }
        }
        settled
    }

    /// 📬️ Drains exact terminal results while retaining them for the independent rerun ledger.
    pub fn take_landed_receipts(&self, instance_id: u32) -> LandedReceiptBatch {
        let key = (self.plugin_id.clone(), instance_id);
        let settled = self.take_landed_settlements(instance_id);
        let held: Vec<_> = {
            let all = actions().lock().unwrap_or_else(PoisonError::into_inner);
            settled.into_iter().filter(|(operation, _)| all.get(&key).is_some_and(|entry| entry.ledger.contains(operation))).collect()
        };
        if !held.is_empty() {
            later_settlements().lock().unwrap_or_else(PoisonError::into_inner).entry(key.clone()).or_default().extend(held);
        }
        receipts().lock().unwrap_or_else(PoisonError::into_inner).remove(&key).map(|mut queue| queue.take()).unwrap_or_default()
    }

    /// 🎬️ [`ProgramBridgeEntry::handle_action`] for a finished action: it returns once the action landed or was refused for good.
    pub async fn handle_action_landed(&self, instance_id: u32, action_json: &str, view_state: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        self.landed(instance_id, SentInvocation { command: false, json: action_json.to_string(), view_state: view_state.clone() }, 0).await
    }

    /// 🎬️ [`ProgramBridgeEntry::handle_command`] for a finished command.
    pub async fn handle_command_landed(&self, instance_id: u32, command_json: &str, view_state: &ViewModel) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        self.landed(instance_id, SentInvocation { command: true, json: command_json.to_string(), view_state: view_state.clone() }, 0).await
    }

    async fn landed(&self, instance_id: u32, sent: SentInvocation, mut attempt: u32) -> Result<semio_framework::kernel::InvocationResult, ProgramFault> {
        let key = (self.plugin_id.clone(), instance_id);
        if attempt == 0 {
            actions().lock().unwrap_or_else(PoisonError::into_inner).entry(key.clone()).or_default().ledger.dispatched(&verb(&sent.json));
        }
        let mut effects = Vec::new();
        loop {
            let answer = if sent.command { self.handle_command(instance_id, &sent.json, &sent.view_state).await } else { self.handle_action(instance_id, &sent.json, &sent.view_state).await };
            let mut result = answer?;
            let operation_field = result.output.get("operationId");
            let operation = operation_field.and_then(semio_framework_value::DslValue::as_str).and_then(|operation| operation.parse::<u64>().ok());
            if operation_field.is_some() && operation.is_none() { return Err(unapplied()); }
            let generation = result.output.get("generation").and_then(semio_framework_value::DslValue::as_str).and_then(|generation| generation.parse::<u64>().ok());
            let operation = match (operation, generation) {
                (Some(operation), Some(generation)) => Some((operation, generation)),
                (Some(_), None) => return Err(unapplied()),
                _ => None,
            };
            let mut mine = None;
            for (finished, fault) in self.take_landed_settlements(instance_id) {
                if Some(finished) == operation {
                    if !matches!(mine, Some(Some(_))) {
                        mine = Some(fault);
                    }
                } else {
                    later_settlements().lock().unwrap_or_else(PoisonError::into_inner).entry(key.clone()).or_default().push((finished, fault));
                }
            }
            match (operation, mine) {
                (Some(_), Some(Some(fault))) if rerun::reruns(&fault.code.0, attempt, false) => {
                    attempt += 1;
                    effects.append(&mut result.requested_effects);
                    continue;
                }
                (Some(_), Some(Some(fault))) => return Err(refusal(fault)),
                (Some(operation), None) => {
                    let mut all = actions().lock().unwrap_or_else(PoisonError::into_inner);
                    let entry = all.entry(key.clone()).or_default();
                    entry.lost += entry.ledger.hold(operation, attempt, sent.json.len(), sent.clone()).len();
                }
                _ => {}
            }
            effects.append(&mut result.requested_effects);
            result.requested_effects = effects;
            return Ok(result);
        }
    }

    /// 🏁️ Settles what finished after its own call: reruns what was overtaken and answers each result, and each refusal, for
    /// the shell to apply or tell.
    pub async fn settle_held(&self, instance_id: u32) -> Vec<Result<semio_framework::kernel::InvocationResult, ProgramFault>> {
        let key = (self.plugin_id.clone(), instance_id);
        let mut finished = later_settlements().lock().unwrap_or_else(PoisonError::into_inner).remove(&key).unwrap_or_default();
        finished.extend(self.take_landed_settlements(instance_id));
        let (mut answers, mut again) = (Vec::new(), Vec::new());
        {
            let mut all = actions().lock().unwrap_or_else(PoisonError::into_inner);
            let Some(entry) = all.get_mut(&key) else { return answers };
            answers.extend((0..std::mem::take(&mut entry.lost)).map(|_| Err(unapplied())));
            for (operation, fault) in finished {
                match entry.ledger.settle(operation, fault.as_ref().map(|fault| fault.code.0.as_str())) {
                    Some(Verdict::Rerun(held)) => again.push(held),
                    Some(Verdict::Refused(_)) => answers.extend(fault.map(|fault| Err(refusal(fault)))),
                    Some(Verdict::Confirmed(_)) | None => {}
                }
            }
        }
        for held in again {
            answers.push(self.landed(instance_id, held.action, held.attempt).await);
        }
        answers
    }

    /// 🚪️ The instance's document is being replaced: what is held is told as not applied and never runs again.
    pub fn close_held(&self, instance_id: u32) {
        let mut all = actions().lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(entry) = all.get_mut(&(self.plugin_id.clone(), instance_id)) {
            entry.lost += entry.ledger.close().len();
        }
    }

    /// 🪦️ Forgets a destroyed instance.
    pub fn forget_held(&self, instance_id: u32) {
        let key = (self.plugin_id.clone(), instance_id);
        actions().lock().unwrap_or_else(PoisonError::into_inner).remove(&key);
        later_settlements().lock().unwrap_or_else(PoisonError::into_inner).remove(&key);
        drop(self.take_landed_settlements(instance_id));
        receipts().lock().unwrap_or_else(PoisonError::into_inner).remove(&key);
    }
}

type Later = BTreeMap<InstanceKey, Vec<((u64, u64), Option<semio_framework::Fault>)>>;

/// 📭️ Settlements of other operations seen while one call waited for its own.
fn later_settlements() -> &'static Mutex<Later> {
    static LATER: OnceLock<Mutex<Later>> = OnceLock::new();
    LATER.get_or_init(Default::default)
}


#[cfg(test)]
mod receipt_tests {
    use super::*;

    #[test]
    fn receipts_keep_generation_and_fail_closed_when_full() {
        let mut queue = ReceiptQueue::default();
        queue.push(LandedReceipt { operation: 7, generation: 1, fault: None });
        queue.push(LandedReceipt { operation: 7, generation: 2, fault: None });
        let batch = queue.take();
        assert_eq!(batch.receipts.iter().map(|r| (r.operation, r.generation)).collect::<Vec<_>>(), vec![(7, 1), (7, 2)]);
        assert!(!batch.overflow);
        for operation in 0..=RECEIPT_CAPACITY as u64 { queue.push(LandedReceipt { operation, generation: 1, fault: None }); }
        assert!(queue.take().overflow);
    }
}
