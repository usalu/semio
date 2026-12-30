//! 📚️ Ordered URL-only acquisition of all assets of one native SVG assembly.

use std::{collections::VecDeque, sync::Arc};
use crate::asset::{IconExportAssetFault, IconExportAssetRequest};
use crate::request::IconRenderSourceFields;
use crate::IconExportFormat;
use crate::IconSvgAssemblyInput;

struct Pending {
    source: IconRenderSourceFields,
    url: String,
}

/// 🚦️ Whether one bounded acquisition turn progressed, waits for delivery, or finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconExportAssemblyStep { Advanced, Waiting, Ready }

/// 📥️ One ordered acquisition, holding at most one live asset request at a time.
pub struct IconExportAssemblyLoad {
    settings: Option<Arc<String>>,
    pending: VecDeque<Pending>,
    active: Option<(Pending, IconExportAssetRequest)>,
    loaded: Vec<IconSvgAssemblyInput>,
    total: usize,
    completed: usize,
    delivered: bool,
    closing: bool,
}

impl IconExportAssemblyLoad {
    /// 🎫️ Admits a compact SVG assembly request; inline payloads need multi-range source custody.
    pub fn from_request(settings: Arc<String>) -> Result<Self, String> {
        if settings.len() > crate::asset_source::REQUEST_BYTE_CAPACITY { return Err("icon assembly settings exceeded their byte budget".into()) }
        let validated = semio_renderer_wgpu_icon_export_vector::validate_request(&settings)?;
        if validated.format != IconExportFormat::Svg { return Err("native icon assembly acquisition currently supports SVG only".into()) }
        let mut request = validated.request;
        let sources = request.sources.take().ok_or("icon assembly source list was missing")?;
        if sources.iter().any(|source| source.asset_url.get(..5).is_some_and(|prefix| prefix.eq_ignore_ascii_case("data:"))) {
            return Err("native icon assembly inline sources are not yet supported".into());
        }
        let total = sources.len();
        let pending = sources.into_iter().map(|source| {
            let url = crate::mesh_assets::mesh_asset_transport_url(&source.asset_url);
            Pending { source, url }
        }).collect();
        Ok(Self { settings: Some(settings), pending, active: None, loaded: Vec::new(), total, completed: 0, delivered: false, closing: false })
    }

    /// 📜️ The original request that must accompany the resulting sources to the SVG consumer.
    pub fn settings(&self) -> Option<&str> { self.settings.as_deref().map(String::as_str) }

    /// 📊️ Delivered assets and total sources, preserving request order.
    pub fn progress(&self) -> (usize, usize) { (self.completed, self.total) }

    /// 👣️ Starts or polls one source; a retryable fault leaves that source at the front of the queue.
    pub fn step(&mut self) -> Result<IconExportAssemblyStep, IconExportAssetFault> {
        if self.closing || self.delivered { return Err(IconExportAssetFault::Rejected("icon assembly acquisition is no longer active".into())) }
        if self.active.is_none() {
            let Some(pending) = self.pending.front() else { return Ok(IconExportAssemblyStep::Ready) };
            let request = IconExportAssetRequest::new(&pending.url)?;
            self.active = Some((self.pending.pop_front().expect("front source"), request));
            return Ok(IconExportAssemblyStep::Advanced);
        }
        let Some(answer) = self.active.as_mut().expect("active source").1.take_ready() else { return Ok(IconExportAssemblyStep::Waiting) };
        let (pending, _) = self.active.take().expect("active source");
        match answer {
            Ok(asset) => {
                self.loaded.push(IconSvgAssemblyInput { source: pending.source, asset });
                self.completed += 1;
                Ok(IconExportAssemblyStep::Advanced)
            }
            Err(fault) => {
                if !fault.is_retryable() { self.closing = true; }
                self.pending.push_front(pending);
                Err(fault)
            }
        }
    }

    /// 📤️ Transfers all asset owners once, only after every requested source is ready.
    pub fn take_sources(&mut self) -> Option<Vec<IconSvgAssemblyInput>> {
        if self.closing || self.delivered || self.active.is_some() || !self.pending.is_empty() { return None }
        self.delivered = true;
        Some(std::mem::take(&mut self.loaded))
    }

    /// 🧹️ Cancels the active request and retires loaded owners in bounded steps.
    pub fn close_step(&mut self) -> bool {
        self.closing = true;
        if let Some((_, request)) = self.active.as_mut() {
            if request.close_step() { self.active = None; }
            return false;
        }
        if self.pending.pop_front().is_some() { return false }
        if let Some(input) = self.loaded.last_mut() {
            if input.asset.close_step() { self.loaded.pop(); }
            return false;
        }
        self.settings = None;
        true
    }

    /// ✅️ Whether the acquisition has retired every owner it still holds.
    pub fn terminal_is_empty(&self) -> bool {
        self.settings.is_none() && self.pending.is_empty() && self.active.is_none() && self.loaded.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(input: serde_json::Value, format: &str) -> Arc<String> {
        let mut request = serde_json::json!({"format":format, "width":64, "height":64, "camera":{"position":[0,-10,0], "target":[0,0,0]}});
        request.as_object_mut().unwrap().extend(input.as_object().unwrap().clone());
        Arc::new(request.to_string())
    }

    #[test]
    fn assembly_input_uses_shared_source_contract_and_order() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🚚️request/🔣️.json")).unwrap();
        for (index, case) in fixture["assemblyCases"].as_array().unwrap().iter().enumerate() {
            let load = IconExportAssemblyLoad::from_request(request(case["input"].clone(), "svg"));
            assert_eq!(load.is_ok(), case["accept"].as_bool().unwrap(), "{index}");
            if let Ok(mut load) = load {
                let expected = case["input"]["sources"].as_array().unwrap();
                assert_eq!(load.pending.iter().map(|pending| pending.source.id.as_str()).collect::<Vec<_>>(), expected.iter().map(|source| source["id"].as_str().unwrap()).collect::<Vec<_>>());
                assert_eq!(load.progress(), (0, expected.len()));
                while !load.close_step() {}
                assert!(load.terminal_is_empty());
            }
        }
    }

    #[test]
    fn assembly_input_refuses_inline_and_non_svg_without_fallback() {
        let inline = serde_json::json!({"sources":[{"id":"one", "assetUrl":"data:model/gltf+json;base64,e30="}]});
        assert_eq!(IconExportAssemblyLoad::from_request(request(inline, "svg")).err().as_deref(), Some("native icon assembly inline sources are not yet supported"));
        assert_eq!(IconExportAssemblyLoad::from_request(request(serde_json::json!({"sources":[]}), "png")).err().as_deref(), Some("native icon assembly acquisition currently supports SVG only"));
    }

    #[test]
    fn empty_assembly_is_delivered_once_and_cancel_retires_queue() {
        let mut empty = IconExportAssemblyLoad::from_request(request(serde_json::json!({"sources":[]}), "svg")).unwrap();
        assert_eq!(empty.step().unwrap(), IconExportAssemblyStep::Ready);
        assert!(empty.take_sources().unwrap().is_empty());
        assert!(empty.take_sources().is_none());
        while !empty.close_step() {}
        assert!(empty.terminal_is_empty());
        let inputs = serde_json::json!({"sources":[{"id":"one", "assetUrl":"/one.glb"},{"id":"two", "assetUrl":"/two.glb"}]});
        let mut load = IconExportAssemblyLoad::from_request(request(inputs, "svg")).unwrap();
        assert_eq!(load.step().unwrap(), IconExportAssemblyStep::Advanced);
        assert_eq!(load.step().unwrap(), IconExportAssemblyStep::Waiting);
        assert!(load.take_sources().is_none());
        while !load.close_step() {}
        assert!(load.terminal_is_empty());
        assert!(load.step().is_err());
    }
}
