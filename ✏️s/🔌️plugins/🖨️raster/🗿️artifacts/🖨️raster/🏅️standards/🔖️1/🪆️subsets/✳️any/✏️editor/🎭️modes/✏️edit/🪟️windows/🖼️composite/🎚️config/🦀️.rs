//! 🎚️ Persisted local navigation for each Raster window.

pub use semio_s_artifact_raster_raster_host_navigation::{RasterCompositeWindowConfig, RasterCompositeWindowConfigMutation, RasterCompositeWindowConfigSet};

semio_s_artifact_raster_raster_host_navigation::raster_navigation_owner!(RasterCompositeWindowConfigOwner, super::RASTER_PLAY_WINDOW_COMPOSITE);
semio_s_artifact_raster_raster_host_navigation::raster_navigation_owner!(RasterNavigatorWindowConfigOwner, crate::modes::edit::windows::navigator::RASTER_PLAY_WINDOW_NAVIGATOR);

pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<RasterCompositeWindowConfigOwner>()?;
    registry.register::<RasterNavigatorWindowConfigOwner>()
}

pub fn addressed(view: &semio_plugin::ViewModel, patch: RasterCompositeWindowConfigSet) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("raster-composite-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("raster-composite-window-stale"))?;
    if kind != super::RASTER_PLAY_WINDOW_COMPOSITE {
        return Err(semio_plugin::Fault::from("raster-composite-window-kind-required"));
    }
    Ok(semio_plugin::WindowConfigMutation::of::<RasterCompositeWindowConfigOwner>(id, RasterCompositeWindowConfigMutation::Set(patch)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_config_matches_schema_and_json_oracle() {
        let schema: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let value: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&RasterCompositeWindowConfig::default())).unwrap();
        assert_eq!(value["selectionMerge"], "replace");
        assert_eq!(value["viewport"]["zoom"], 1.0);
        assert!(schema["properties"]["selectionMerge"]["enum"].as_array().unwrap().contains(&value["selectionMerge"]));
    }
}

#[cfg(test)]
mod owner_tests {
    use super::*;
    use semio_plugin::WindowConfigOwner;
    #[test]
    fn navigation_window_kinds_have_distinct_owners() {
        assert_eq!(RasterCompositeWindowConfigOwner::WINDOW_KIND_ID, "raster-composite");
        assert_eq!(RasterNavigatorWindowConfigOwner::WINDOW_KIND_ID, "raster-navigator");
        assert_ne!(RasterCompositeWindowConfigOwner::WINDOW_KIND_ID, RasterNavigatorWindowConfigOwner::WINDOW_KIND_ID);
    }
    #[test]
    fn camera_mutation_preserves_other_windows() {
        use semio_plugin::WindowConfigApplyMutation;
        let mut left = RasterCompositeWindowConfig::default();
        let right = RasterCompositeWindowConfig::default();
        let navigator = RasterCompositeWindowConfig::default();
        let mutation = RasterCompositeWindowConfigMutation::Set(RasterCompositeWindowConfigSet { x: Some(4.0), y: Some(5.0), zoom: Some(2.0), camera_initialized: Some(true), ..Default::default() });
        let _inverse = mutation.exchange(&mut left).unwrap();
        assert_eq!((left.viewport.x, left.viewport.y, left.viewport.zoom), (4.0, 5.0, 2.0));
        assert_eq!(right, RasterCompositeWindowConfig::default());
        assert_eq!(navigator, RasterCompositeWindowConfig::default());
        assert!(!navigator.camera_initialized);
    }

    #[test]
    fn unrelated_window_updates_compose_and_undo_without_restoring_stale_fields() {
        use protocol::{OpBinary, OpText};
        use semio_plugin::WindowConfigApplyMutation;
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        let patches: Vec<RasterCompositeWindowConfigSet> = semio_framework_pack_json::from_json_str(
            &fixture["updates"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).unwrap();
        let mut state = RasterCompositeWindowConfig::default();
        let mut inverses = Vec::new();
        for (patch, expected) in patches.into_iter().zip(fixture["updates"].as_array().unwrap()) {
            let mutation = RasterCompositeWindowConfigMutation::Set(patch);
            assert!(mutation.admissible());
            let text = mutation.print_op();
            let mut expected = expected.clone();
            expected["kind"] = "set".into();
            assert_eq!(serde_json::from_str::<serde_json::Value>(&text).unwrap(), expected);
            assert_eq!(RasterCompositeWindowConfigMutation::parse_op(&text).unwrap(), mutation);
            let pack = mutation.encode_op().unwrap();
            let decoded = RasterCompositeWindowConfigMutation::decode_op(&pack).unwrap();
            assert_eq!(decoded, mutation);
            inverses.push(decoded.exchange(&mut state).unwrap());
        }
        let actual: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&state)).unwrap();
        assert_eq!(actual, fixture["result"]);
        for inverse in inverses.into_iter().rev() {
            inverse.exchange(&mut state).unwrap();
        }
        assert_eq!(state, RasterCompositeWindowConfig::default());
    }

    #[test]
    fn navigation_addresses_each_split_and_navigator_instance() {
        let instances = [("left", "raster-composite"), ("right", "raster-composite"), ("navigator", "raster-navigator")];
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_instances = instances.iter().map(|(id, kind)| semio_plugin::ViewWindowInstance { id: (*id).into(), window_kind_id: (*kind).into() }).collect();
        for (id, kind) in instances {
            view.window_id = Some(id.into());
            let mutation = addressed_for_window(&view, RasterCompositeWindowConfigSet { zoom: Some(1.0), ..Default::default() }).unwrap();
            assert_eq!(mutation.window_id(), id);
            assert_eq!(mutation.window_kind_id(), kind);
        }
        view.window_id = Some("missing".into());
        assert!(addressed_for_window(&view, RasterCompositeWindowConfigSet { zoom: Some(1.0), ..Default::default() }).is_err());
    }

}

/// 🎯️ Addresses navigation to the owning window instance.
pub fn addressed_for_window(view: &semio_plugin::ViewModel, patch: RasterCompositeWindowConfigSet) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("raster-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("raster-window-stale"))?;
    let mutation = RasterCompositeWindowConfigMutation::Set(patch);
    match kind {
        super::RASTER_PLAY_WINDOW_COMPOSITE => Ok(semio_plugin::WindowConfigMutation::of::<RasterCompositeWindowConfigOwner>(id, mutation)),
        crate::modes::edit::windows::navigator::RASTER_PLAY_WINDOW_NAVIGATOR => Ok(semio_plugin::WindowConfigMutation::of::<RasterNavigatorWindowConfigOwner>(id, mutation)),
        _ => Err(semio_plugin::Fault::from("raster-window-kind-required")),
    }
}

/// 🪟️ Reads the configuration of the addressed Composite or Navigator window.
pub fn current_for_window<'a, C>(view: &'a semio_plugin::ConfigView<'_, C>) -> Option<&'a RasterCompositeWindowConfig> {
    view.window::<RasterCompositeWindowConfigOwner>().or_else(|| view.window::<RasterNavigatorWindowConfigOwner>())
}
