//! 🏠️ Frames photo preview cache.
pub const WINDOW_KIND_ID: &str = "remodeling-frames";
pub const MODEL_WINDOW_KIND_ID: &str = "remodeling-main";
pub fn accepts_window_kind(kind: &str) -> bool { matches!(kind, WINDOW_KIND_ID | MODEL_WINDOW_KIND_ID) }
const WINDOW_KIND_MAX_LEN: usize = WINDOW_KIND_ID.len();
const SLOTS: usize = 24;
#[path = "🏠️preview-cache.rs"]
mod shared;
pub use shared::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_selection_replans_without_crossing_window_or_source_identity() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️model-preview.json")).unwrap();
        let word = |key: &str| fixture[key].as_str().unwrap();
        let stamp = PreviewDocumentStamp { generation: 7, revision: [1; 32], provisional: 0 };
        let revision = [2; 32];
        let mut view = semio_plugin::ViewModel::new(semio_plugin::Locale::En, semio_plugin::Terminology::Native);
        view.window_id = Some(word("window").into());
        view.window_instances.push(semio_framework::ViewWindowInstance { id: word("window").into(), window_kind_id: word("modelKind").into() });
        let mut cache = ModelPreviewCache::new();
        assert!(cache.refresh_context(stamp, word("window"), revision, &view));
        assert!(cache.observe_model_selection(stamp, word("window"), revision, word("camera")));
        assert_eq!(cache.model_selection(stamp, word("window"), revision), Some(word("camera")));
        let claim = PreviewClaim { window_id: word("window"), source_id: word("source"), document: stamp, request_epoch: revision };
        assert_eq!(cache.offer(&claim, &[word("source")], None), PreviewOffer::Offered);
        assert!(cache.observe_model_selection(stamp, word("window"), revision, word("otherCamera")));
        assert_eq!(cache.inspect(&claim), PreviewRequestStatus::Offered);
        assert_eq!(cache.model_selection(stamp, word("window"), revision), Some(word("otherCamera")));
        assert!(cache.lookup(stamp.generation, word("otherSource")).is_none());
        assert!(cache.model_selection(stamp, word("window"), [3; 32]).is_none());
        view.window_instances[0].window_kind_id = word("foreignKind").into();
        assert!(!cache.refresh_context(stamp, word("window"), revision, &view));
        view.window_instances[0].window_kind_id = word("framesKind").into();
        assert!(cache.refresh_context(stamp, word("window"), revision, &view));
    }

    #[test]
    fn model_selection_is_included_in_funded_retirement() {
        let mut cache = ModelPreviewCache::new();
        let stamp = PreviewDocumentStamp { generation: 1, revision: [1; 32], provisional: 0 };
        assert!(cache.observe_model_selection(stamp, "model", [2; 32], "camera"));
        cache.begin_close();
        assert!(!cache.is_closed());
        assert!(cache.retire_demand(65536).unwrap().copy_bytes > 0);
    }
}
