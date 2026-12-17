//! 🎫️ Transaction turns retain the guest's complete exchange until their owner publishes and retires it.

use super::{protocol::{AppCommand, AppFrame}, wasm_program_exchange::{exchange, next_seq}, ExchangeOutcome, KernelClient, ProgramFault};

/// 🚦️ The expected transaction phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransactionPhase { Prepare, Commit, Rollback }

/// 📦️ A complete turn, including effects and surfaces even when its terminal frame is invalid.
pub struct TransactionTurn {
    pub sequence: u64,
    pub outcome: ExchangeOutcome,
    pub terminal: Result<usize, String>,
}

fn terminal(frames: &[AppFrame], sequence: u64, txn: &str, phase: TransactionPhase) -> Result<usize, String> {
    let mut found = None;
    for (index, frame) in frames.iter().enumerate() {
        let terminal = match frame {
            AppFrame::TransactionPrepared { txn_id, .. } => Some((TransactionPhase::Prepare, txn_id.as_str())),
            AppFrame::TransactionCommitted { txn_id, .. } => Some((TransactionPhase::Commit, txn_id.as_str())),
            AppFrame::TransactionRolledBack { txn_id } => Some((TransactionPhase::Rollback, txn_id.as_str())),
            AppFrame::Error { in_reply_to: Some(reply), .. } if *reply == sequence => {
                if found.replace(index).is_some() { return Err("multiple transaction terminals".into()); }
                continue;
            }
            AppFrame::Error { .. } => return Err("uncorrelated transaction error".into()),
            _ => None,
        };
        if let Some((actual, id)) = terminal {
            if actual != phase || id != txn { return Err("transaction terminal authority mismatch".into()); }
            if found.replace(index).is_some() { return Err("multiple transaction terminals".into()); }
        }
    }
    found.ok_or_else(|| "missing transaction terminal".into())
}

/// 📬️ Executes one explicit phase and gives its owner the complete turn and validated terminal index.
pub async fn transaction_turn(client: &KernelClient, instance: u32, txn: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    let bytes = origin.len().checked_add(prepared_child_ops.len()).and_then(|initial| prepared_ops.iter().try_fold(initial, |sum, op| sum.checked_add(op.len())));
    if txn.is_empty() || txn.len() > 512 || prepared_ops.len() > 1024 || bytes.is_none_or(|size| size > 1_048_576)
        || (phase != TransactionPhase::Prepare && (!prepared_ops.is_empty() || !origin.is_empty() || !prepared_child_ops.is_empty())) {
        return Err(ProgramFault::from("transaction turn exceeds its authority".to_string()));
    }
    let sequence = next_seq();
    let command = match phase {
        TransactionPhase::Prepare => AppCommand::TransactionPrepare { seq: sequence, txn_id: txn.into(), mutation_id: String::new(), payload: Vec::new(), prepared_ops, origin, prepared_child_ops },
        TransactionPhase::Commit => AppCommand::TransactionCommit { seq: sequence, txn_id: txn.into() },
        TransactionPhase::Rollback => AppCommand::TransactionRollback { seq: sequence, txn_id: txn.into() },
    };
    let outcome = exchange(client, instance, vec![command]).await?;
    let terminal = terminal(&outcome.frames, sequence, txn, phase);
    Ok(TransactionTurn { sequence, outcome, terminal })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_authority_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("transaction-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let frames = case["frames"].as_array().unwrap().iter().map(|value| match value["kind"].as_str().unwrap() {
                "prepare" => AppFrame::TransactionPrepared { txn_id: value["txn"].as_str().unwrap().into(), foreign: Vec::new(), rejection: Vec::new() },
                "commit" => AppFrame::TransactionCommitted { txn_id: value["txn"].as_str().unwrap().into(), edit_id: "edit".into() },
                "rollback" => AppFrame::TransactionRolledBack { txn_id: value["txn"].as_str().unwrap().into() },
                "error" => AppFrame::Error { in_reply_to: value["reply"].as_u64(), fault: vec![1], report: Vec::new() },
                _ => panic!("unknown fixture frame"),
            }).collect::<Vec<_>>();
            let phase = match case["phase"].as_str().unwrap() { "prepare" => TransactionPhase::Prepare, "commit" => TransactionPhase::Commit, _ => TransactionPhase::Rollback };
            assert_eq!(terminal(&frames, 1, "txn", phase).is_ok(), case["accepted"].as_bool().unwrap(), "{case}");
        }
    }
}
