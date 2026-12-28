//! 🧰️ Shared Forms editor law fixtures.
    use crate::editor::forms::*;
use crate::{editor::forms::commands::add_question, editor::forms::commands::add_question_option, editor::forms::commands::add_step, editor::forms::commands::add_vector_field, editor::forms::commands::drop_question_kind, editor::forms::commands::export_snapshot, editor::forms::commands::move_question, editor::forms::commands::move_step, editor::forms::commands::patch_question_options, editor::forms::commands::patch_questions, editor::forms::commands::patch_step, editor::forms::commands::patch_vector_field, editor::forms::commands::remove_question, editor::forms::commands::remove_question_option, editor::forms::commands::remove_step, editor::forms::commands::remove_vector_field, editor::forms::commands::set_active_example, editor::forms::commands::set_contributions, editor::forms::commands::set_spec_json, editor::forms::commands::update_form};
use semio_s_artifact_forms_forms_commands_try::editor::forms::commands::{next_step, previous_step, reset_try, set_try_value, set_try_value_step, set_try_values, submit};
use crate::{forms_config::FormsConfig, forms_config::FormsConfigMutation};
use crate::{editor::forms::modes::blueprint, editor::forms::modes::fill, editor::forms::modes::responses};
use crate::{editor::forms::commands::export_responses, editor::forms::commands::discard_response};
use crate::{editor::forms::commands::export_table, editor::forms::commands::import_table_file, editor::forms::commands::import_table_request};
use crate::editor::forms::modes::blueprint::windows::builder;
use crate::editor::forms::terminology::forms_play_labels;
use crate::{editor::forms::support, editor::forms::support::FORMS_INTERACTION_FIELDS, editor::forms::support::FORMS_INTERACTION_GRANULARITY_SECTION};
use crate::{FormQuestion, FormsSnapshot, FORMS_DOCUMENT_SCHEMA};
use semio_framework_pack_json::object;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::EditorApp;
use semio_plugin::HierarchyProvider;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry_and_members};
    use semio_plugin::{App, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};
    
    pub type FormsApp = VcsArtifactApp<EditorApp<FormsPlayApp>, crate::FormsMembers>;
    
    /// 🧪️ An app instance with its concrete command registry and retained job proofs, bound to the
    /// live runtime instance `meta("local")` addresses — without the binding every `dispatch_typed`
    /// is refused with `interactive-job.live-instance` ("typed command … does not belong to the live
    /// instance").
    pub async fn forms_app() -> OwnedFormsApp {
        let arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry_and_members::<EditorApp<FormsPlayApp>, crate::FormsMembers>(forms_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        OwnedFormsApp(app, scope, arena)
    }

    /// 🔚 A mounted forms app that RETIRES ITSELF. A live `ArtifactStore` asserts in `Drop`
    /// (`artifact store reached Drop without its exact terminal-empty shallow-shell witness`) unless
    /// it walked its bounded close loop first, so owning the close in the fixture — rather than
    /// asking every law to remember a trailing `close(&mut app)` — is what makes a law that fails an
    /// assertion report ITS failure instead of a close panic. Skipped while unwinding, where the
    /// original panic is the report worth keeping. Derefs to the bare app for every read and dispatch.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct OwnedFormsApp(pub FormsApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope, pub semio_plugin::artifact_app_laws::FixtureUiArena);

    impl OwnedFormsApp {
        /// 🔚 Walks the bounded close protocol; idempotent (a terminal-empty app returns at once).
        pub fn close(&mut self) {
            close(self);
        }
    }

    impl std::ops::Deref for OwnedFormsApp {
        type Target = FormsApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for OwnedFormsApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for OwnedFormsApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                self.close();
            }
        }
    }
    
    /// 🚧️ SDK GAP (w0-f-report Gap 3): `new_app_with_registry`/`assert_declared_actions_bridge_to_commands`
    /// still take `fn() -> App` (the pre-migration manifest wrapper), unchanged for this ticket —
    /// `create_forms_app` now returns `AppDefinition`, so wrap it in a throwaway `App` (empty examples)
    /// rather than widen the framework test context signature.
    fn forms_manifest_for_tests() -> App {
        App { definition: create_forms_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("forms", FormsPlayApp, forms_manifest_for_tests, "../../..");
    
    /// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline, and the
    /// `kind` default declared on `addQuestion` materializes host-side.
    pub async fn forms_app_with_registry() -> OwnedFormsApp {
        forms_app().await
    }

    /// 🔁️ Drives one dispatched typed operation to quiescence the way the plugin host does, draining
    /// EVERY result page — on a mounted app `dispatch_typed` only QUEUES the operation, so a test
    /// reading `app.snapshot()` straight afterwards observes the pre-dispatch document.
    pub async fn settle(app: &mut OwnedFormsApp) -> semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation")
    }

    /// 🧹️ Closes every store the wrapper opened. A live `ArtifactStore` asserts in `Drop` unless it
    /// was driven to its terminal-empty shallow shell, so every fixture that mounts an app must end here.
    pub fn close(app: &mut OwnedFormsApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    }
    
    pub async fn config(app: &FormsApp) -> std::sync::Arc<FormsConfig> {
        let files = app.config_pack().await.expect("config pack");
        store::os_store::text_format::parse_document_pack::<FormsConfig, FormsConfigMutation>(&files.pack, &files.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("config projection").snapshot
    }
    
    pub fn action_args(value: &serde_json::Value) -> semio_framework_value::DslValue {
        semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON"))
    }
    
    pub async fn dispatch_command_verb(app: &mut OwnedFormsApp, command_id: &str, args: Option<semio_framework_value::DslValue>, meta: &semio_plugin::ActionMeta) -> Result<InvocationResult, semio_framework_job::OriginalTurnFailure> {
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "forms".into(), app_id: create_forms_app().id.clone() }, command_id: command_id.into() };
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, args, None, meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await
    }

    pub async fn dispatch(app: &mut OwnedFormsApp, command: FormsCommand) -> InvocationResult {
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        settle(app).await;
        result
    }
    
    pub async fn render(app: &mut OwnedFormsApp, body_key: &str) -> String {
        let view = if body_key == FORMS_PLAY_BODY_TRY {
            ViewModel {
                window_id: Some("forms-try-test".into()),
                window_instances: vec![semio_plugin::ViewWindowInstance { id: "forms-try-test".into(), window_kind_id: support::FORMS_PLAY_WINDOW_TRY.into() }],
                ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
            }
        } else {
            ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &view, app.1.cx()).await.expect("rendered component JSON")
    }
    
    /// 🧩️ A host contribution registering `"buildingComponent"` as an extension question kind rendered
    /// by `forms-module-procedural` — shared by every test exercising the extension-question path.
    pub fn building_component_contributions() -> Vec<ProgramContributionEntry> {
        vec![ProgramContributionEntry {
            plugin_id: "forms-module-procedural".into(),
            topic_contribution: Some(semio_plugin::TopicContribution::new(
                "forms.questionKind",
                semio_framework_value::DslValue::object([
                    ("appId".to_string(), semio_framework_value::DslValue::String("forms-module-procedural".to_string())),
                    ("questionKind".to_string(), semio_framework_value::DslValue::String("buildingComponent".to_string())),
                    ("label".to_string(), semio_framework_value::ToValue::to_value(&LocalizedLabel::native("Building Component", "Bauteil"))),
                    ("iconId".to_string(), semio_framework_value::DslValue::String("building".to_string())),
                    ("paramsBodyKey".to_string(), semio_framework_value::DslValue::String("params".to_string())),
                    ("previewBodyKey".to_string(), semio_framework_value::DslValue::String("preview".to_string())),
                ]),
            )),
        }]
    }
    
    /// 🧩️ A standalone `buildingComponent` question, for tests that exercise `render_extension_question`
    /// directly without going through a full document.
    pub fn building_component_question() -> FormQuestion {
        let mut question = crate::editor::forms::questions::question_shell("geometry".into(), "Geometry".into(), "buildingComponent".into());
        question.example_id = Some("hexagonal-mushroom-column".into());
        question.params = Some(crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl(&semio_framework_pack_json::json!({ "height": 6.0, "radius": 0.5, "sides": 6.0 })));
        question
    }
