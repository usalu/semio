//! 🔌️ Gateway exchange: the calls a live guest instance answers, guarded the same on every platform. See [`super`].

use super::ProgramBridgeEntry;
use semio_framework::kernel::PureCommandRequest;
use semio_framework_value::DslValue;
use serde_json::Value;

#[cfg(target_arch = "wasm32")]
#[path = "🌐️browser/🦀️.rs"]
mod browser;

/// 🚫️ A refused shell call: the gateway's fault code and its English and German message.
pub type GatewayRefusal = (&'static str, String);

/// 🚫️ Words one refusal in English and German.
pub fn gateway_refusal(code: &'static str, english: &str, german: &str) -> GatewayRefusal { (code, format!("{english} — {german}")) }

/// 🔇️ The refusal of an instance that could not be asked.
pub(crate) fn refused_read(error: impl std::fmt::Display) -> GatewayRefusal {
    gateway_refusal("plugin.unavailable", &format!("the instance could not answer: {error}"), "die Instanz konnte nicht antworten")
}

/// 🔀️ The three exchanges one platform owes the agent artifact route.
pub(crate) trait PlatformGatewayExchange {
    /// 📨️ Answers one guest call other than a history snapshot.
    async fn exchange_guest_call(&self, instance: u32, expected_artifact_id: &str, command: &Value, cancelled: impl Fn() -> bool + Clone + 'static) -> Result<Value, GatewayRefusal>;
    /// 🔭️ Previews one invocation without effects and answers a frame that carries its `output`.
    async fn exchange_preview(&self, instance: u32, request: &PureCommandRequest) -> Result<Value, String>;
    /// 🖱️ Captures the instance's local interaction.
    async fn exchange_selection(&self, instance: u32, artifact_ref: &str, cancelled: impl Fn() -> bool + Clone + 'static) -> Result<DslValue, String>;
}

/// 📬️ Returns a versioned history frame only while the addressed document identity remains stable.
pub async fn gateway_read(program: &ProgramBridgeEntry, instance: u32, expected_artifact_id: &str) -> Result<Value, String> {
    let before = program.read_app_document_identity(instance).await.map_err(|e| e.to_string())?;
    if before.app_instance_id != instance { return Err("document identity changed instance".into()); }
    let artifact = before.parent_document_id.as_deref().filter(|id| !id.is_empty()).ok_or("document identity has no artifact id")?;
    if artifact != expected_artifact_id { return Err("document identity changed artifact".into()); }
    let patch = program.read_history(instance).await.map_err(|e| e.to_string())?;
    let frame = serde_json::json!({"version":1,"kind":"historySnapshot","artifactId":artifact,"headEditId":patch.head_edit_id(),"cursor":patch.cursor.to_string()});
    let after = program.read_app_document_identity(instance).await.map_err(|e| e.to_string())?;
    if before != after { return Err("document changed during gateway read".into()); }
    Ok(frame)
}

impl ProgramBridgeEntry {
    /// 📮️ Answers every gateway call the guest instance alone can answer, only while its document identity stays the named one.
    pub async fn gateway_call(&self, instance: u32, expected_artifact_id: &str, command: &Value, cancelled: impl Fn() -> bool + Clone + 'static) -> Result<Value, GatewayRefusal> {
        let stopped = || gateway_refusal("budget.exceeded", "the call was cancelled", "der Aufruf wurde abgebrochen");
        if cancelled() { return Err(stopped()); }
        let kind = command["kind"].as_str().unwrap_or_default();
        if kind == "exportMedia" { return self.exchange_guest_call(instance, expected_artifact_id, command, cancelled).await; }
        if kind == "readHistory" { return self.gateway_history(instance, expected_artifact_id).await.map_err(refused_read); }
        let before = self.read_app_document_identity(instance).await.map_err(refused_read)?;
        if before.app_instance_id != instance || before.parent_document_id.as_deref() != Some(expected_artifact_id) { return Err(gateway_refusal("app.command.rejected", "the instance holds another artifact", "die Instanz hält ein anderes Artefakt")); }
        let frame = self.exchange_guest_call(instance, expected_artifact_id, command, cancelled.clone()).await?;
        if cancelled() { return Err(stopped()); }
        if !matches!(kind, "resolveConflict" | "setMergePolicy") && self.read_app_document_identity(instance).await.map_err(refused_read)? != before { return Err(gateway_refusal("app.command.rejected", "the document changed during the read", "das Dokument hat sich während des Lesens geändert")); }
        Ok(frame)
    }

    /// 🔭️ Previews one invocation without effects.
    pub async fn gateway_preview(&self, instance: u32, request: &PureCommandRequest) -> Result<Value, String> {
        self.exchange_preview(instance, request).await
    }

    /// 🖱️ Captures the instance's local interaction.
    pub async fn gateway_selection(&self, instance: u32, artifact_ref: &str, cancelled: impl Fn() -> bool + Clone + 'static) -> Result<DslValue, String> {
        self.exchange_selection(instance, artifact_ref, cancelled).await
    }

    /// 📜️ Reads the history of the exact bound artifact.
    pub async fn gateway_history(&self, instance: u32, expected_artifact_id: &str) -> Result<Value, String> {
        gateway_read(self, instance, expected_artifact_id).await
    }
}
