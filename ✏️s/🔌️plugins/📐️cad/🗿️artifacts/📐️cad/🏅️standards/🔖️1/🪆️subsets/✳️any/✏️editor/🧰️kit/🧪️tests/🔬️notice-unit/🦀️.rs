mod tests {
    use super::*;
    use semio_s_artifact_cad_cad_inferences::linked_edit::CadUnlinkWarning;

    fn warning(origin: &str, model: &str) -> CadUnlinkWarning {
        CadUnlinkWarning { code: "cad.link.models-unlinked", origin_model_id: origin.into(), model_id: model.into(), primitive_ids: vec!["face-a".into()] }
    }

    /// 📣️ One `cad.notice` event per distinct warning, its models relabelled, carrying the code the en+de texts resolve from.
    #[test]
    fn unlink_warnings_become_one_labelled_notice_event_each() {
        let warnings = vec![warning("brep-1", "brep-2"), warning("brep-1", "brep-2"), warning("brep-1", "brep-3")];
        let events = cad_unlink_notice_events(&warnings, &|id| format!("label-{id}"));
        assert_eq!(events.len(), 2);
        assert!(events.iter().all(|event| event.kind == "cad.notice"));
        let payload = &events[0].payload;
        assert_eq!(payload.get("code").and_then(|value| value.as_str()), Some("cad.link.models-unlinked"));
        assert_eq!(payload.get("severity").and_then(|value| value.as_str()), Some("warning"));
        assert_eq!(payload.get("params").and_then(|params| params.get("origin")).and_then(|value| value.as_str()), Some("label-brep-1"));
        assert_eq!(payload.get("params").and_then(|params| params.get("model")).and_then(|value| value.as_str()), Some("label-brep-2"));
    }

    /// 🔗️ Entries without a primitive move pass through untouched and publish no notice.
    #[test]
    fn entries_without_primitive_moves_pass_through() {
        let snapshot = semio_s_artifact_cad_cad_model::snapshot::empty_cad_snapshot();
        let children = ChildContentView::default();
        let entries = vec![CadToolEntry::Remove { id: "object-a".into() }];
        let (resolved, events) = cad_resolve_primitive_moves(&snapshot, &children, entries.clone()).expect("nothing to resolve");
        assert_eq!(resolved, entries);
        assert!(events.is_empty());
    }
}
