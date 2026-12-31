//! 📖️ The native exchange: guest reads, writes, exports and previews from the addressed live program instance.

use super::ProgramBridgeEntry;
use super::gateway_exchange::{GatewayRefusal, PlatformGatewayExchange, gateway_refusal, refused_read};
use semio_framework::kernel::PureCommandRequest;
use crate::protocol::{AppCommand, AppFrame};
use semio_renderer_wgpu_kernel_protocol::ExchangeOutcome;

fn encoded(bytes: &[u8]) -> String { semio_framework_io_base64::base64_standard_encode(bytes) }

fn state_frame(state: serde_json::Value) -> serde_json::Value { serde_json::json!({"version":1,"kind":"state","state":state}) }

/// 📨️ The guest command one read kind of the shell channel stands for.
pub fn guest_read_command(command: &serde_json::Value, seq: u64) -> Option<AppCommand> {
    let query = || serde_json::to_vec(command.get("query").unwrap_or(&serde_json::Value::Null)).unwrap_or_default();
    Some(match command["kind"].as_str()? {
        "readArtifact" => AppCommand::ReadDocument { seq },
        "readChildHeads" => AppCommand::ReadChildHeads { seq },
        "readConfigState" => AppCommand::ReadConfig { seq },
        "readDraftState" => AppCommand::ReadDraft { seq },
        "readWindowConfigState" => AppCommand::ReadWindowConfigs { seq },
        "readHistoryPatch" => AppCommand::ReadHistory { seq },
        "readConflictState" | "resolveConflict" | "setMergePolicy" => AppCommand::ReadConflicts { seq },
        "readDecodedState" | "readSnapshotPack" => AppCommand::ReadState { seq, query: query() },
        _ => return None,
    })
}

/// 🖼️ Projects the guest's correlated answer of one read as the gateway's frame.
pub fn guest_read_frame(kind: &str, seq: u64, frames: &[AppFrame]) -> Result<serde_json::Value, GatewayRefusal> {
    let unreadable = |error: String| gateway_refusal("app.command.rejected", &format!("the instance answered unreadably: {error}"), "die Antwort der Instanz ist nicht lesbar");
    for frame in frames {
        let answer = match frame {
            AppFrame::Error { in_reply_to, fault, .. } if *in_reply_to == Some(seq) => {
                let detail = wire_json(fault).ok().flatten().and_then(|value| value["message"].as_str().map(str::to_owned)).unwrap_or_else(|| String::from_utf8_lossy(fault).into_owned());
                return Err(gateway_refusal("app.command.rejected", &format!("the instance refused: {detail}"), "die Instanz hat abgelehnt"));
            }
            AppFrame::Document { in_reply_to, pack, spr, .. } if *in_reply_to == seq && kind == "readArtifact" => serde_json::json!({"version":1,"kind":"artifact","pack":encoded(pack),"spr":encoded(spr)}),
            AppFrame::ChildHeads { in_reply_to, entries } if *in_reply_to == seq && kind == "readChildHeads" => serde_json::json!({"version":1,"kind":"childHeads","members":entries.iter().map(|entry| serde_json::json!({"key":format!("child:{}/{}", entry.slot, entry.child_id),"pack":encoded(&entry.head_pack)})).collect::<Vec<_>>()}),
            AppFrame::Config { in_reply_to, pack, spr, ops } if *in_reply_to == seq && kind == "readConfigState" => state_frame(serde_json::json!({"ops":ops,"pack":encoded(pack),"spr":encoded(spr)})),
            AppFrame::Draft { in_reply_to, pack, spr, ops } if *in_reply_to == seq && kind == "readDraftState" => state_frame(serde_json::json!({"ops":ops,"pack":encoded(pack),"spr":encoded(spr)})),
            AppFrame::WindowConfigs { in_reply_to, entries } if *in_reply_to == seq && kind == "readWindowConfigState" => state_frame(serde_json::Value::Array(entries.iter().map(|entry| serde_json::json!({"windowId":entry.window_id,"windowKindId":entry.window_kind_id,"envelope":encoded(&entry.envelope_pack)})).collect())),
            AppFrame::HistorySnapshot { in_reply_to, history_patch } if *in_reply_to == seq && kind == "readHistoryPatch" => state_frame(wire_json(history_patch).map_err(unreadable)?.unwrap_or_default()),
            AppFrame::Conflicts { in_reply_to, conflicts } if *in_reply_to == Some(seq) => state_frame(wire_json(conflicts).map_err(unreadable)?.unwrap_or_default()),
            AppFrame::State { in_reply_to, state } if *in_reply_to == seq && kind == "readDecodedState" => state_frame(serde_json::from_slice(state).map_err(|error| unreadable(error.to_string()))?),
            AppFrame::State { in_reply_to, state } if *in_reply_to == seq && kind == "readSnapshotPack" => serde_json::json!({"version":1,"kind":"snapshotPack","pack":encoded(state)}),
            _ => continue,
        };
        return Ok(answer);
    }
    Err(gateway_refusal("plugin.unavailable", "the instance sent no answer", "die Instanz hat nicht geantwortet"))
}

fn wire_json(bytes: &[u8]) -> Result<Option<serde_json::Value>, String> {
    if bytes.is_empty() { return Ok(None); }
    let value = semio_os_kernel::pack_rt::decode_wire_value(bytes).map_err(|error| error.to_string())?;
    Ok(Some(value.into()))
}

fn preview_lane(bytes: &[u8]) -> Result<Vec<String>, String> {
    if bytes.is_empty() { return Ok(Vec::new()); }
    let ops = semio_os_kernel::os_spr::io::binary::causal::decode_ops_vec(bytes).map_err(|error| format!("{error:?}"))?;
    Ok(ops.iter().map(|op| semio_framework_io_base64::base64_standard_encode(op)).collect())
}

/// 🔭️ Projects the one correlated, effect-free `Emit` answer of a pure command as the gateway's `emit` frame.
fn preview_frame(seq: u64, frames: &[AppFrame]) -> Result<serde_json::Value, String> {
    let mut found = None;
    for frame in frames {
        match frame {
            AppFrame::Emit { in_reply_to, document_ops, config_ops, draft_ops, output, diagnostics, child_ops } => {
                if *in_reply_to != seq || found.is_some() { return Err("preview answer is not the single correlated one".into()); }
                if !child_ops.is_empty() { return Err("preview touches owned children".into()); }
                if wire_json(diagnostics)?.is_some_and(|value| value.as_array().is_none_or(|entries| !entries.is_empty())) { return Err("preview reported diagnostics".into()); }
                let ops = serde_json::json!({"document": preview_lane(document_ops)?, "config": preview_lane(config_ops)?, "draft": preview_lane(draft_ops)?});
                found = Some(serde_json::json!({"version":1,"kind":"emit","ops":ops,"warnings":[],"output":wire_json(output)?}));
            }
            AppFrame::Error { fault, .. } => return Err(String::from_utf8_lossy(fault).into_owned()),
            _ => {}
        }
    }
    found.ok_or_else(|| "preview produced no answer".into())
}

/// ⏱️ The longest one media export may run.
const EXPORT_DEADLINE: std::time::Duration = std::time::Duration::from_secs(300);
/// 📏️ The largest export descriptor the gateway accepts.
const EXPORT_DESCRIPTOR_BYTES: usize = 16384;

impl ProgramBridgeEntry {
    /// 📤️ Exports one port of the exact bound document in bounded pages, cancelling the guest's operation on every refusal.
    async fn gateway_export(&self, instance: u32, port: &str, cancelled: &impl Fn() -> bool) -> Result<serde_json::Value, GatewayRefusal> {
        let identity = self.read_app_document_identity(instance).await.map_err(refused_read)?;
        let document = identity.parent_document_id.clone().ok_or_else(|| gateway_refusal("plugin.unavailable", "the instance holds no document to export", "die Instanz hält kein Dokument zum Exportieren"))?;
        let handle = self.submit_media_export(instance, port, &document, identity.base_revision, None, 0).await.map_err(refused_read)?;
        let answer = self.collect_gateway_export(instance, port, &handle, cancelled).await;
        if answer.is_err() { let _ = self.cancel_media_export(instance, &handle).await; }
        answer
    }

    async fn collect_gateway_export(&self, instance: u32, port: &str, handle: &crate::protocol::MediaExportHandleWire, cancelled: &impl Fn() -> bool) -> Result<serde_json::Value, GatewayRefusal> {
        let started = std::time::Instant::now();
        let check = || {
            if cancelled() { return Err(gateway_refusal("budget.exceeded", "the export was cancelled", "der Export wurde abgebrochen")); }
            if started.elapsed() >= EXPORT_DEADLINE { return Err(gateway_refusal("budget.exceeded", "the export ran too long", "der Export dauerte zu lange")); }
            Ok(())
        };
        let broken = |english: &str| gateway_refusal("app.command.rejected", english, "der Export ist fehlgeschlagen");
        let complete = loop {
            check()?;
            let status = self.poll_media_export(instance, handle).await.map_err(refused_read)?;
            if status.handle != *handle { return Err(broken("the export answered for another operation")); }
            match status.state {
                crate::protocol::MediaExportStateWire::Running => semio_framework_async::yield_once().await,
                crate::protocol::MediaExportStateWire::Cancelled => return Err(gateway_refusal("budget.exceeded", "the export was cancelled", "der Export wurde abgebrochen")),
                crate::protocol::MediaExportStateWire::Failed => return Err(broken(&format!("the export failed: {}", status.detail))),
                crate::protocol::MediaExportStateWire::Complete => break status,
            }
        };
        if complete.total_bytes > semio_plugin::ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES as u64 || complete.descriptor.is_empty() || complete.descriptor.len() > EXPORT_DESCRIPTOR_BYTES { return Err(broken("the export exceeds its bounds")); }
        let mut data = Vec::new();
        loop {
            check()?;
            let chunk = self.take_media_export_chunk(instance, handle).await.map_err(refused_read)?;
            if chunk.handle != *handle || (chunk.data.is_empty() && !chunk.terminal) { return Err(broken("the export answered an invalid page")); }
            data.extend_from_slice(&chunk.data);
            if data.len() as u64 > complete.total_bytes { return Err(broken("the export overran its length")); }
            if chunk.terminal { break; }
            semio_framework_async::yield_once().await;
        }
        if data.len() as u64 != complete.total_bytes { return Err(broken("the export ended short of its length")); }
        Ok(serde_json::json!({"version":1,"kind":"exported","port":port,"descriptor":encoded(&complete.descriptor),"data":encoded(&data)}))
    }
}

impl PlatformGatewayExchange for ProgramBridgeEntry {
    async fn exchange_guest_call(&self, instance: u32, _expected_artifact_id: &str, command: &serde_json::Value, cancelled: impl Fn() -> bool + Clone + 'static) -> Result<serde_json::Value, GatewayRefusal> {
        let kind = command["kind"].as_str().unwrap_or_default();
        if kind == "exportMedia" { return self.gateway_export(instance, command["port"].as_str().unwrap_or_default(), &cancelled).await; }
        let ordinal = |key: &str| command[key].as_u64().and_then(|value| u8::try_from(value).ok()).ok_or_else(|| gateway_refusal("app.command.rejected", &format!("`{key}` is not an ordinal"), "der Wert ist keine Ordnungszahl"));
        let write = match kind {
            "resolveConflict" => { let (conflict_id, resolution) = (command["conflictId"].as_str().unwrap_or_default().to_string(), ordinal("resolution")?); Some(self.gateway_exchange(instance, |seq| AppCommand::ResolveConflict { seq, conflict_id, resolution }).await.map_err(refused_read)?) }
            "setMergePolicy" => { let policy = ordinal("policy")?; Some(self.gateway_exchange(instance, |seq| AppCommand::SetMergePolicy { seq, policy }).await.map_err(refused_read)?) }
            _ => None,
        };
        if let Some((seq, outcome)) = &write {
            if outcome.frames.iter().any(|frame| matches!(frame, AppFrame::Error { in_reply_to, .. } if *in_reply_to == Some(*seq))) { guest_read_frame(kind, *seq, &outcome.frames)?; }
        }
        if guest_read_command(command, 0).is_none() { return Err(gateway_refusal("app.command.rejected", &format!("this shell does not answer `{kind}`"), "diese Shell beantwortet diesen Aufruf nicht")); }
        let (seq, outcome) = self.gateway_exchange(instance, |seq| guest_read_command(command, seq).expect("checked read command")).await.map_err(refused_read)?;
        guest_read_frame(kind, seq, &outcome.frames)
    }

    async fn exchange_preview(&self, instance: u32, request: &PureCommandRequest) -> Result<serde_json::Value, String> {
        let (seq, outcome) = self.preview_command(instance, request).await.map_err(|error| error.to_string())?;
        self.preview_gateway_frame(seq, outcome)
    }

    async fn exchange_selection(&self, instance: u32, _artifact_ref: &str, cancelled: impl Fn() -> bool + Clone + 'static) -> Result<semio_framework_value::DslValue, String> {
        self.read_local_interaction(instance, cancelled).await.map(|capture| semio_framework_value::ToValue::to_value(&capture)).map_err(|error| error.to_string())
    }
}

impl ProgramBridgeEntry {
    /// 📬️ Accepts a preview only when its whole turn is effect-free.
    pub fn preview_gateway_frame(&self, seq: u64, outcome: ExchangeOutcome) -> Result<serde_json::Value, String> {
        if !outcome.effects.is_empty() { return Err("preview requested host effects".into()); }
        preview_frame(seq, &outcome.frames)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 📖️ The read corpus shared with the TypeScript shell.
    #[test]
    fn shell_reads_match_the_shared_corpus() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json")).unwrap();
        let bytes = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
        for (case, seq) in fixture["reads"].as_array().unwrap().iter().zip(1u64..) {
            let (kind, answer) = (case["kind"].as_str().unwrap(), &case["answer"]);
            let frame = match kind {
                "readArtifact" => AppFrame::Document { in_reply_to: seq, pack: bytes(&answer["pack"]), spr: bytes(&answer["spr"]), ops: String::new() },
                "readConfigState" => AppFrame::Config { in_reply_to: seq, pack: bytes(&answer["pack"]), spr: bytes(&answer["spr"]), ops: text(&answer["ops"]) },
                "readDraftState" => AppFrame::Draft { in_reply_to: seq, pack: bytes(&answer["pack"]), spr: bytes(&answer["spr"]), ops: text(&answer["ops"]) },
                "readWindowConfigState" => AppFrame::WindowConfigs { in_reply_to: seq, entries: answer["windows"].as_array().unwrap().iter().map(|entry| crate::protocol::WindowConfigPackEntry { window_id: text(&entry["windowId"]), window_kind_id: text(&entry["windowKindId"]), envelope_pack: bytes(&entry["envelope"]) }).collect() },
                "readChildHeads" => AppFrame::ChildHeads { in_reply_to: seq, entries: answer["members"].as_array().unwrap().iter().map(|entry| crate::protocol::ChildHeadPackEntry { slot: text(&entry["slot"]), child_id: text(&entry["childId"]), dialect: Default::default(), head_pack: bytes(&entry["pack"]), owner: Default::default() }).collect() },
                "readDecodedState" => AppFrame::State { in_reply_to: seq, state: serde_json::to_vec(&answer["state"]).unwrap() },
                "readSnapshotPack" => AppFrame::State { in_reply_to: seq, state: bytes(&answer["bytes"]) },
                other => panic!("unknown read {other}"),
            };
            assert!(guest_read_command(case, seq).is_some(), "{kind}");
            let mut expected = case["frame"].clone();
            expected["version"] = 1.into();
            assert_eq!(guest_read_frame(kind, seq, &[frame]), Ok(expected), "{}", case["name"]);
        }
        assert_eq!(guest_read_frame("readArtifact", 1, &[]).unwrap_err().0, "plugin.unavailable");
    }

    #[test]
    fn preview_acceptance_portable_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧳️wasm-program-exchange/preview-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let emit = AppFrame::Emit {
                in_reply_to: case["frameSeq"].as_u64().unwrap(),
                document_ops: Vec::new(),
                config_ops: Vec::new(),
                draft_ops: Vec::new(),
                output: Vec::new(),
                diagnostics: if case["diagnostics"] == true { semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::DslValue::from(serde_json::json!(["refused"]))) } else { Vec::new() },
                child_ops: if case["children"] == true { vec![1] } else { Vec::new() },
            };
            let frames = if case["empty"] == true { Vec::new() } else if case["duplicate"] == true { vec![emit.clone(), emit] } else { vec![emit] };
            assert_eq!(preview_frame(case["seq"].as_u64().unwrap(), &frames).is_ok(), case["accepted"].as_bool().unwrap(), "{case}");
        }
    }
}
