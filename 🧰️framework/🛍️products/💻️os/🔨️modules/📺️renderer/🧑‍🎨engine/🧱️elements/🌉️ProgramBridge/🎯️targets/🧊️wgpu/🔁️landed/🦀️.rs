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
    ledger: RerunLedger<SentInvocation>,
    lost: usize,
}

type InstanceKey = (String, u32);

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
fn take_settlements(instance: u32) -> Vec<(u64, Option<semio_framework::Fault>)> {
    native_settlements::take(instance)
}

#[cfg(target_arch = "wasm32")]
fn take_settlements(_instance: u32) -> Vec<(u64, Option<semio_framework::Fault>)> {
    Vec::new()
}

impl ProgramBridgeEntry {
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
            let operation = result.output.get("operationId").and_then(semio_framework_value::DslValue::as_str).and_then(|operation| operation.parse::<u64>().ok());
            let mut mine = None;
            for (finished, fault) in take_settlements(instance_id) {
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
        finished.extend(take_settlements(instance_id));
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
        drop(take_settlements(instance_id));
    }
}

type Later = BTreeMap<InstanceKey, Vec<(u64, Option<semio_framework::Fault>)>>;

/// 📭️ Settlements of other operations seen while one call waited for its own.
fn later_settlements() -> &'static Mutex<Later> {
    static LATER: OnceLock<Mutex<Later>> = OnceLock::new();
    LATER.get_or_init(Default::default)
}

