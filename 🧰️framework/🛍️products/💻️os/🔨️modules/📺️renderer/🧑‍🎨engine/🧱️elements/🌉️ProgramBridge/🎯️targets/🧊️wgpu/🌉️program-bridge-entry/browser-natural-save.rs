//! 📤 A browser-prepared natural file stays owned until explicitly aborted.
use super::*;
use wasm_bindgen::closure::Closure;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreparedIdentity { app_instance_id: u32, parent_document_id: String, base_revision: String }

/// 🧭 The full actor frontier captured while preparing the page token.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BrowserNaturalFrontier {
    pub app_instance_id: u32,
    pub generation: String,
    pub revision: String,
    pub document_revision: String,
    pub topology_revision: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PreparedReply { token: String, name: String, total_bytes: u64, identity: PreparedIdentity, frontier: BrowserNaturalFrontier }

/// 🧳 Owns a sealed page token and the live session/progress callbacks.
pub struct BrowserPreparedNaturalSave {
    program: ProgramBridgeEntry,
    instance: u32,
    token: Option<String>,
    name: String,
    total_bytes: u64,
    identity: protocol::AppDocumentIdentity,
    frontier: BrowserNaturalFrontier,
    cancelled: Rc<dyn Fn() -> bool>,
    _cancelled: Closure<dyn Fn() -> bool>,
    _progress: Closure<dyn Fn(f64, JsValue)>,
}

fn valid_token(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() == 36 && bytes.iter().enumerate().all(|(index, byte)| match index {
        8 | 13 | 18 | 23 => *byte == b'-',
        14 => *byte == b'4',
        19 => matches!(*byte, b'8' | b'9' | b'a' | b'b'),
        _ => byte.is_ascii_digit() || (b'a'..=b'f').contains(byte),
    })
}

impl BrowserPreparedNaturalSave {
    pub fn identity(&self) -> &protocol::AppDocumentIdentity { &self.identity }
    pub fn frontier(&self) -> &BrowserNaturalFrontier { &self.frontier }
    pub fn name(&self) -> &str { &self.name }
    pub fn total_bytes(&self) -> u64 { self.total_bytes }

    /// 🔎 Rechecks the original actor, document and full frontier without committing.
    pub async fn recheck(&self) -> Result<(), ProgramFault> {
        if self.token.is_none() || (self.cancelled)() { return Err("natural-save.source-retired".into()); }
        let first = self.program.read_app_document_identity(self.instance).await?;
        if (self.cancelled)() || first != self.identity { return Err("natural-save.source-changed".into()); }
        let args = Array::new();
        args.push(&JsValue::from_f64(f64::from(self.instance)));
        let reply = call_js(self.program.js_bridge(), "readDocumentFrontier", &args).await.map_err(ProgramFault::from)?;
        let json = reply.as_string().filter(|value| value.len() <= 4096).ok_or("natural-save.frontier")?;
        let frontier: BrowserNaturalFrontier = serde_json::from_str(&json).map_err(|_| "natural-save.frontier")?;
        if (self.cancelled)() || frontier != self.frontier { return Err("natural-save.frontier-changed".into()); }
        let last = self.program.read_app_document_identity(self.instance).await?;
        if (self.cancelled)() || last != self.identity { return Err("natural-save.source-changed".into()); }
        Ok(())
    }

    /// ↩️ Retires the exact page token; a refusal leaves the owner intact.
    pub async fn abort(&mut self) -> Result<(), ProgramFault> {
        let Some(token) = self.token.as_deref() else { return Ok(()) };
        let args = Array::new();
        args.push(&JsValue::from_f64(f64::from(self.instance)));
        args.push(&JsValue::from_str(token));
        call_js(self.program.js_bridge(), "abortNaturalSave", &args).await.map_err(ProgramFault::from)?;
        self.token = None;
        Ok(())
    }
}

impl Drop for BrowserPreparedNaturalSave {
    fn drop(&mut self) {
        let Some(token) = self.token.take() else { return };
        let program = self.program.clone();
        let instance = self.instance;
        semio_renderer_wgpu_host_base::spawn_app_task(async move {
            let args = Array::new();
            args.push(&JsValue::from_f64(f64::from(instance)));
            args.push(&JsValue::from_str(&token));
            let _ = call_js(program.js_bridge(), "abortNaturalSave", &args).await;
        });
    }
}

impl ProgramBridgeEntry {
    /// 📥 Drains and seals a declared browser export without committing page delivery.
    pub async fn prepare_browser_natural_save(
        &self, instance: u32, app: &str, format_json: &str, filename: &str,
        cancelled: Rc<dyn Fn() -> bool>, progress: Rc<dyn Fn(u64, Option<u64>)>,
    ) -> Result<BrowserPreparedNaturalSave, ProgramFault> {
        if cancelled() || format_json.len() > 4096 || filename.is_empty() || filename.len() > 512 {
            return Err("natural-save.invalid-owner".into());
        }
        let cancel_callback = Rc::clone(&cancelled);
        let cancel = Closure::wrap(Box::new(move || cancel_callback()) as Box<dyn Fn() -> bool>);
        let progress_callback = Rc::clone(&progress);
        let progress = Closure::wrap(Box::new(move |done: f64, total: JsValue| {
            if !done.is_finite() || done < 0.0 || done.fract() != 0.0 || done > 9_007_199_254_740_991.0 { return; }
            let total = total.as_f64().filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0 && *value <= 9_007_199_254_740_991.0).map(|value| value as u64);
            progress_callback(done as u64, total);
        }) as Box<dyn Fn(f64, JsValue)>);
        let args = Array::new();
        args.push(&JsValue::from_f64(f64::from(instance)));
        args.push(&JsValue::from_str(app));
        args.push(&JsValue::from_str(format_json));
        args.push(&JsValue::from_str(filename));
        args.push(cancel.as_ref());
        args.push(progress.as_ref());
        let reply = call_js(self.js_bridge(), "prepareNaturalSave", &args).await.map_err(ProgramFault::from)?;
        let json = reply.as_string().filter(|value| value.len() <= 8192).ok_or("natural-save.reply")?;
        let reply: PreparedReply = serde_json::from_str(&json).map_err(|_| "natural-save.reply")?;
        let revision = reply.identity.base_revision.parse::<u64>().map_err(|_| "natural-save.revision")?;
        let valid_revision = |value: &str| value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        let generation = reply.frontier.generation.parse::<u64>().map_err(|_| "natural-save.frontier")?;
        if reply.frontier.app_instance_id != instance || generation.to_string() != reply.frontier.generation || !valid_revision(&reply.frontier.revision) || !valid_revision(&reply.frontier.document_revision) || !valid_revision(&reply.frontier.topology_revision) || u64::from_str_radix(&reply.frontier.document_revision[..16], 16).ok() != Some(revision) {
            return Err("natural-save.frontier".into());
        }
        if !valid_token(&reply.token) || reply.name != filename || reply.total_bytes > 9_007_199_254_740_991 || reply.identity.app_instance_id != instance || reply.identity.parent_document_id.is_empty() || reply.identity.parent_document_id.chars().count() > 512 || revision.to_string() != reply.identity.base_revision {
            return Err("natural-save.reply-authority".into());
        }
        let identity = protocol::AppDocumentIdentity { app_instance_id: instance, parent_document_id: Some(reply.identity.parent_document_id), base_revision: revision };
        let prepared = BrowserPreparedNaturalSave { program: self.clone(), instance, token: Some(reply.token), name: reply.name, total_bytes: reply.total_bytes, identity, frontier: reply.frontier, cancelled: Rc::clone(&cancelled), _cancelled: cancel, _progress: progress };
        prepared.recheck().await?;
        Ok(prepared)
    }
}
