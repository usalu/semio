//! 🧬️ Drawing editor unit prelude: the imports and the mounted drawing fixture context every unit law crate shares.

#![allow(unused_imports)]

pub mod context {
    use semio_s_artifact_draw_drawing::editor_manifest::create_drawing_app;
    use semio_s_artifact_draw_drawing_editor::{DRAWING_BOUNDED_TOOL_IDS, DRAWING_GESTURE_TOOL_IDS, DRAWING_IMAGE_TOOL_IDS, DRAWING_IMPORT_TOOL_IDS, DrawingBoundedCommandJobFactory, DrawingCommand, DrawingGestureOperationJobFactory, DrawingPlayApp, args_bridge, drawing_active_utility};
    use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_DEFAULT_UTILITY, DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY, DRAWING_POINT_DOMAIN, DRAWING_POINT_GRANULARITY};
    use semio_s_artifact_draw_drawing_scene_mounted as geometry_session;
    use semio_s_artifact_draw_drawing_editor_interaction::panels::catalogue::DRAWING_PLAY_BODY_CATALOGUE;
    use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::{DRAWING_PLAY_BODY_COMPOSITE, DRAWING_PLAY_WINDOW_CANVAS};
    use semio_s_artifact_draw_drawing_editor_interaction::panels::layers::DRAWING_PLAY_BODY_LAYERS;
    use semio_s_artifact_draw_drawing_editor_tool::{DrawingGesturePreview, DrawingSession, canvas_commit_draft, canvas_double_click, canvas_draft_backspace, canvas_escape, canvas_pointer_move, canvas_pointer_up};
    use semio_s_artifact_draw_drawing_editor::image_job::DrawingImageCommandJobFactory;
    use semio_s_artifact_draw_drawing_editor::import_job::DrawingImportCommandJobFactory;
    use semio_s_artifact_draw_drawing_editor_commands::{add_layer, combine_boolean, commit_document, delete_layer, delete_selection, drop_layer_kind, drop_on_layer_tree, duplicate_layer, edit_fill, edit_path, edit_selection, engagement_input, engagement_submit, export_document, import_image, import_document, load_document_json, move_layer, patch_layer, patch_layers, set_active_example, set_camera, set_camera_zoom, set_selected_opacity, replace_document, toggle_layer_visible};
    use semio_s_artifact_draw_drawing_editor_tool as canvas_pointer_down;
    use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas as canvas_window;
    use semio_s_artifact_draw_drawing_editor_commands::cycle_selection::{gesture_next, gesture_previous};
    use semio_s_artifact_draw_drawing_editor_commands::nudge_selection::{nudge_selection_down, nudge_selection_down_fast, nudge_selection_left, nudge_selection_left_fast, nudge_selection_right, nudge_selection_right_fast, nudge_selection_up, nudge_selection_up_fast};
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{ActionMeta, App, EditorApp, PluginApp, VcsArtifactApp, ViewModel};

    pub type DrawingApp = VcsArtifactApp<EditorApp<DrawingPlayApp>>;

    /// 📐️ Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct DrawingAppFixture(pub DrawingApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

    impl DrawingAppFixture {
        /// 🎨️ Polls the mounted drawing under its original caller until preparation yields the pending effects.
        pub async fn prepared_effects(&mut self, view: Option<&ViewModel>) -> Vec<semio_framework::kernel::Effect> {
            use semio_plugin::artifact_app_laws::{OriginalFixtureCaller, fixture_renew_turn};
            let grant = self.1.cx().original_turn_ceiling().0;
            for _ in 0..OriginalFixtureCaller::maximum_turns() {
                let cx = self.1.cx();
                fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), grant).expect("drawing preparation turn");
                if let Some(effects) = self.0.pending_effects(view, cx).await.expect("drawing pending effects") {
                    return effects;
                }
            }
            panic!("drawing preparation exceeded its caller's turn bound")
        }
    }

    impl std::ops::Deref for DrawingAppFixture {
        type Target = DrawingApp;

        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for DrawingAppFixture {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for DrawingAppFixture {
        fn drop(&mut self) {
            if std::thread::panicking() || self.0.close_terminal_is_empty() {
                return;
            }
            semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
        }
    }

    /// ✏️ `DrawingPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime
    /// `ArtifactApp` — `EditorApp<DrawingPlayApp>` (SDK adapter, contract §2.1) is the real
    /// `ArtifactApp` implementor `VcsArtifactApp` wraps, exactly the way
    /// `PluginBuilder::editor::<DrawingPlayApp>` builds it.

    /// 🧪️ Draw fixtures carry the production manifest and its exact registered factories.
    pub async fn drawing_app() -> DrawingAppFixture {
        static IO: std::sync::Once = std::sync::Once::new();
        IO.call_once(|| semio_os_kernel::io::io_mechanism::io_register(semio_s_artifact_draw_drawing::io().entries).expect("register the Drawing serializers"));
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<EditorApp<DrawingPlayApp>>(|| App { definition: create_drawing_app(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        DrawingAppFixture(app, scope)
    }


    /// 🧰️ Captures the host-owned active utility in one operation's invocation context.
    pub fn meta_with_utility(utility: &str) -> ActionMeta {
        let mut action_meta = meta("local");
        let authoring = semio_s_artifact_draw_drawing_editor_interaction::DRAWING_AUTHORING_TOOLS.contains(&utility);
        action_meta.view_state = Some(ViewModel { window_id: Some("drawing-canvas".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "drawing-canvas".into(), window_kind_id: "drawing-composite".into() }], active_utility_id: (!authoring).then(|| utility.into()), active_tool_id: authoring.then(|| utility.into()), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.into());
        action_meta
    }
}

pub(super) use semio_s_artifact_draw_drawing::editor_manifest::create_drawing_app;
pub(super) use semio_s_artifact_draw_drawing_editor::{DRAWING_BOUNDED_TOOL_IDS, DRAWING_GESTURE_TOOL_IDS, DRAWING_IMAGE_TOOL_IDS, DRAWING_IMPORT_TOOL_IDS, DrawingBoundedCommandJobFactory, DrawingCommand, DrawingGestureOperationJobFactory, DrawingPlayApp, args_bridge, drawing_active_utility};
pub(super) use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_DEFAULT_UTILITY, DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY, DRAWING_POINT_DOMAIN, DRAWING_POINT_GRANULARITY};
pub(super) use semio_s_artifact_draw_drawing_scene_mounted as geometry_session;
pub(super) use semio_s_artifact_draw_drawing_editor_interaction::panels::catalogue::DRAWING_PLAY_BODY_CATALOGUE;
pub(super) use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas::{DRAWING_PLAY_BODY_COMPOSITE, DRAWING_PLAY_WINDOW_CANVAS};
pub(super) use semio_s_artifact_draw_drawing_editor_interaction::panels::layers::DRAWING_PLAY_BODY_LAYERS;
pub(super) use semio_s_artifact_draw_drawing_editor_tool::{DrawingGesturePreview, DrawingSession, canvas_commit_draft, canvas_double_click, canvas_draft_backspace, canvas_escape, canvas_pointer_move, canvas_pointer_up};
pub(super) use semio_s_artifact_draw_drawing_editor::image_job::DrawingImageCommandJobFactory;
pub(super) use semio_s_artifact_draw_drawing_editor::import_job::DrawingImportCommandJobFactory;
pub(super) use semio_s_artifact_draw_drawing_editor_commands::toggle_layer_locked;
pub(super) use semio_s_artifact_draw_drawing_editor_commands::{add_layer, combine_boolean, commit_document, delete_layer, delete_selection, drop_layer_kind, drop_on_layer_tree, duplicate_layer, edit_fill, edit_path, edit_selection, engagement_input, engagement_submit, export_document, import_image, import_document, load_document_json, move_layer, patch_layer, patch_layers, set_active_example, set_camera, set_camera_zoom, set_selected_opacity, replace_document, toggle_layer_visible};
pub(super) use semio_s_artifact_draw_drawing_editor_tool as canvas_pointer_down;
pub(super) use semio_s_artifact_draw_drawing_editor_tool::modes::edit::windows::canvas as canvas_window;
pub(super) use semio_s_artifact_draw_drawing_editor_commands::cycle_selection::{gesture_next, gesture_previous};
pub(super) use semio_s_artifact_draw_drawing_editor_commands::nudge_selection::{nudge_selection_down, nudge_selection_down_fast, nudge_selection_left, nudge_selection_left_fast, nudge_selection_right, nudge_selection_right_fast, nudge_selection_up, nudge_selection_up_fast};
pub(super) use semio_s_artifact_draw_drawing_editor::{DRAWING_ADD_LAYER_TOOL_IDS, DRAWING_REGION_TOOL_IDS};
pub(super) use semio_s_artifact_draw_drawing_editor_commands::{set_snap_grid, set_snap_objects, set_tool_option, set_keep_tool_active};
pub(super) use semio_s_artifact_draw_drawing_editor_commands::artboard::{fit_artboard_to_drawing, set_artboard_size};
pub(super) use semio_s_artifact_draw_drawing_editor_commands::view_window::{fit_artboard, fit_drawing, fit_selection, set_grid_spacing, set_grid_visible, set_rulers_visible, zoom_actual, zoom_in, zoom_out};
pub(super) use semio_s_artifact_draw_drawing_model::layer_id;
pub(super) use semio_s_artifact_draw_drawing_model::default_drawing_document;
pub(super) use semio_s_artifact_draw_drawing_examples::demo::semio_drawing_example_json;
pub(super) use semio_s_artifact_draw_drawing_model::{snapshot::DrawingSnapshot, DrawingLayerNode, DRAWING_DOCUMENT_SCHEMA};
pub(super) use semio_plugin::kernel::Effect;
pub(super) use semio_plugin::{artifact_app_laws as artifact_laws, ConfigView, PluginApp, ViewModel, SET_ACTIVE_UTILITY_ACTION_ID};

pub(super) fn retire_owned_fixture_view(meta: semio_plugin::ActionMeta) {
    let view = std::sync::Arc::try_unwrap(meta.view_state.expect("fixture view")).expect("the closed app returned all aliases of its fixture view");
    semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_wallet().close_owned(view);
}
pub(super) use self::context::{drawing_app, meta_with_utility, DrawingApp, DrawingAppFixture};
