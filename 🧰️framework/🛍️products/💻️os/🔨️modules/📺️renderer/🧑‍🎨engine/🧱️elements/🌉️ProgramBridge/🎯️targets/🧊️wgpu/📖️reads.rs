//! 📖️ Native gateway reads from the addressed live program instance.

use super::ProgramBridgeEntry;

/// 📬️ Returns a versioned gateway frame only while the addressed document identity remains stable.
pub async fn gateway_read(program: &ProgramBridgeEntry, instance: u32, expected_artifact_id: &str, kind: &str) -> Result<serde_json::Value, String> {
    let before = program.read_app_document_identity(instance).await.map_err(|e| e.to_string())?;
    if before.app_instance_id != instance { return Err("document identity changed instance".into()); }
    let artifact = before.parent_document_id.as_deref().filter(|id| !id.is_empty()).ok_or("document identity has no artifact id")?;
    if artifact != expected_artifact_id { return Err("document identity changed artifact".into()); }
    let frame = match kind {
        "readHistory" => {
            let patch = program.read_history(instance).await.map_err(|e| e.to_string())?;
            let head = patch.upserts.iter().find(|entry| entry.applied).map(|entry| entry.action_id.as_str()).unwrap_or_default();
            serde_json::json!({"version":1,"kind":"historySnapshot","artifactId":artifact,"headEditId":head,"cursor":patch.cursor.to_string()})
        }
        "readArtifact" => {
            return Err("bounded artifact read is unavailable".into());
        }
        _ => return Err("unknown gateway read".into()),
    };
    let after = program.read_app_document_identity(instance).await.map_err(|e| e.to_string())?;
    if before != after { return Err("document changed during gateway read".into()); }
    Ok(frame)
}

impl ProgramBridgeEntry {
    /// 📜️ Reads the history of the exact bound artifact.
    pub async fn gateway_history(&self, instance: u32, expected_artifact_id: &str) -> Result<serde_json::Value, String> {
        gateway_read(self, instance, expected_artifact_id, "readHistory").await
    }
}
