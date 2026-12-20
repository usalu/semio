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
    #[test]
    fn spatial_export_preserves_the_selected_model_elements_and_their_topology() {
        use semio_framework_value::{DslValue, FromValue};
        let document = semio_s_artifact_cad_cad_inferences::forest_play_scene();
        let children = ChildContentView::default();
        let mut view = CadPlayView::of(&document, &children, CadPlayRuntime::default(), CadInteractionSnapshot::default());
        let pane = CadPaneId::all().into_iter().find(|pane| view.panes.pane(*pane).objects.iter().any(|object| !object.primitives.is_empty())).expect("fixture has modeled topology");
        let object = view.panes.pane(pane).objects.iter().find(|object| !object.primitives.is_empty()).unwrap();
        let id = object.id.clone();
        let expected = model_element_from_cad_object(object);
        let empty = export_spatial_json(&view, &children, "selected", Some(pane)).unwrap();
        assert!(empty.get("models").and_then(DslValue::as_array).unwrap().is_empty());
        view.interaction.ids.push(id.clone());

        let selected = export_spatial_json(&view, &children, "selected", Some(pane)).unwrap();
        assert_eq!(selected.get("schema").and_then(DslValue::as_str), Some("spatial.modelspace"));
        let models = selected.get("models").and_then(DslValue::as_array).unwrap();
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].get("id").and_then(DslValue::as_str), Some(pane.model_definition_id()));
        let model = SemioModelSnapshot::from_value(models[0].get("semioModel").unwrap().clone()).unwrap();
        assert_eq!(model.elements.len(), 1);
        assert_eq!(model.elements[0].id, id);
        assert_eq!(model.elements[0].placement, expected.placement);
        assert_eq!(model.elements[0].psets, expected.psets);
        let breps = selected.get("breps").and_then(DslValue::as_array).unwrap();
        assert_eq!(breps.len(), 1);
        let topology = semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot::from_value(breps[0].get("snapshot").unwrap().clone()).unwrap();
        assert!(!topology.vertices.is_empty());

        let all = export_spatial_json(&view, &children, "modelspace", None).unwrap();
        let all_models = all.get("models").and_then(DslValue::as_array).unwrap();
        assert!(all_models.len() > models.len());
        let current = export_spatial_json(&view, &children, "current", Some(pane)).unwrap();
        let current_members = current.get("models").and_then(DslValue::as_array).unwrap();
        assert_eq!(current_members.len(), 1);
        let model = SemioModelSnapshot::from_value(current_members[0].get("semioModel").unwrap().clone()).unwrap();
        assert_eq!(model.elements.len(), view.panes.pane(pane).objects.len());
    }
    #[test]
    fn spatial_export_keeps_parametric_extent_without_a_kernel_local_geometry_id() {
        use semio_s_artifact_stdio_semio_model::schema::snapshot::GeometryRef;
        let object = make_object_for_typology("spatial.shape.primitive.box", 0, CadPaneId::Shape);
        let mut element = model_element_from_cad_object(&object);
        assert!(matches!(element.geometry, GeometryRef::Brep { .. }));
        assert!(remove_kernel_local_spatial_primitive(&mut element, &object, None));
        assert_eq!(element.geometry, GeometryRef::None);
        let portable = cad_object_from_model_element(&element);
        assert_eq!(portable.extent, object.extent);
        assert_eq!(portable.origin, object.origin);
        assert_eq!(portable.label, object.label);
        assert!(portable.primitives.is_empty());
    }
}
