//! 🧰️ The one shared app test harness: compiled once as this crate, mounted as `context` by every editor test target instead of being re-compiled into each of them.

extern crate semio_os_kernel as pack;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_process_process3d_editor::*;
use semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_APP_ID;
use semio_s_artifact_process_process3d_commands::{camera, contribution, cursor, document, engagement, inspector, media, step, stock, sun, workshop, world};
use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, PROCESS3D_DEFAULT_UTILITY, Process3dConfigSetCamera, Process3dConfigSetContributions, Process3dConfigSetCursor, Process3dConfigSetEngagementInput, Process3dConfigSetSun, Process3dConfigSetUtilityRequest};
use semio_s_artifact_process_process3d_modes;
use semio_s_artifact_process_process3d_modes::windows::workpiece;
use semio_s_artifact_process_process3d_panels::{catalogue, document as document_panel, inspection, workshop as workshop_panel};
use semio_s_artifact_process_process3d_presence::{Process3dPresence, Process3dPresenceMutation};
use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText as _;
use semio_s_artifact_process_process3d_model::{snapshot::Capability, snapshot::CapabilityRule, snapshot::MachineCatalog, snapshot::MachineCatalogs, snapshot::MeasureRecipe, snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::StepOrigin, snapshot::Stock, snapshot::WorkingSolid, snapshot::WorkshopMachine};
use semio_framework::kernel::Effect;
use semio_framework::{DslValue, InteractiveJobClassification, ToolExecutionContract, ToolFactoryKey, ToolJobFactory, ToolJobFactoryError};
use semio_framework_job::InteractiveJobCloseStep;
use semio_plugin::retained_command::{ArtifactCommandWork, ArtifactCommandWorkStep, ArtifactRetainedCommandJob, ArtifactRetainedCommandPayload, BoundedArtifactCommandWork};
use semio_plugin::ActionArgDef;
use semio_plugin::ActionArgOption;
use semio_plugin::ActionDefinition;
use semio_plugin::ActionKind;
use semio_plugin::AppActionRegistry;
use semio_plugin::AppDefinition;
use semio_plugin::AppOperationContext;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactKindSpec;
use semio_plugin::ArtifactOwnedToolJobFactory;
use semio_plugin::ArtifactOwnedToolJobRequest;
use semio_plugin::ArtifactToolFactoryRegistry;
use semio_plugin::ArtifactView;
use semio_plugin::CommandDefinition;
use semio_plugin::ConfigView;
use semio_plugin::ContextMenuItemSpec;
use semio_plugin::ContextMenuRequest;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::FaultCode;
use semio_plugin::FaultOrigin;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_plugin::InteractionRef;
use semio_ui_locale::Label;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MediaClass;
use semio_plugin::MediaError;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
use semio_plugin::Menu;
use semio_plugin::MergeMode;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
use semio_plugin::OsMediaCapability;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;
use semio_plugin::UtilityCategory;
use semio_plugin::UtilityDefinition;
use semio_plugin::WindowMeasure;
use std::collections::HashMap;
use pack::snapshot::ArtifactPack;
use semio_framework_2d_compute::EngineHandles;
use camera::set_camera;
use contribution::set_contributions;
use cursor::{set_cursor, step_cursor, step_cursor_back, step_cursor_forward};
use document::{set_active_example, set_snapshot};
use engagement::{engagement_abort, engagement_input, engagement_submit};
use inspector::patch_inspector;
use media::{export_model, import_model_file, load_model_request};
use step::{add_step, move_step, remove_selected_step, remove_step, set_step_enabled, update_step};
use stock::set_stock;
use sun::{set_sun_azimuth, set_sun_elevation, set_sun_intensity, toggle_sun};
use workshop::{add_workshop_machine, remove_workshop_machine, update_workshop_machine};
use world::world_pointer_down;
use semio_plugin::artifact_app_laws::{close_registered_fixture_app, dispatch_fixture_action, meta, new_app_with_registry_and_members, render_registered_fixture_app, OriginalFixtureScope};
use semio_plugin::{ActionMeta, ArtifactEditor, EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};

type Process3dFixtureMembers = <Process3dPlayApp as ArtifactEditor>::Members;

/// ✏️ `Process3dPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime
/// `ArtifactApp` — `EditorApp<Process3dPlayApp>` (SDK adapter, contract §2.1) is the real
/// `ArtifactApp` implementor `VcsArtifactApp` wraps, exactly the way
/// `PluginBuilder::editor::<Process3dPlayApp>` builds it.
pub type Process3dRawApp = VcsArtifactApp<EditorApp<Process3dPlayApp>, Process3dFixtureMembers>;

/// 🧪️ A fixture app that retires its stores on the way out. A registry-backed `VcsArtifactApp`
/// asserts on `Drop` that its artifact store reached the terminal-empty shallow shell
/// (`🏪️store/🦀️.rs`'s witness), so a bare drop aborts the whole test binary. The framework's own
/// `context::close_registered_fixture_app` caps the drain at 64 turns of one item each
/// (`🔌️plugin/🦀️.rs:6699-6709`), which this app — 31 tool jobs plus five stores — outgrows, so the
/// pump runs here instead and is bounded only far enough to be a runaway guard.
/// `Deref`/`DerefMut` keep every call site writing `&mut app` exactly as before. The drain never
/// panics while the thread is ALREADY unwinding — a second panic in a destructor aborts the whole
/// binary and hides the assertion that actually failed.
/// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
/// scope pays the caller's terminal retirement after the paid app close. Field `2` holds the UI value arena for the app's whole life, so every render and close runs against a registered lifetime owner.
pub struct Process3dApp(pub Process3dRawApp, pub OriginalFixtureScope, semio_plugin::artifact_app_laws::FixtureUiArena);

impl Process3dApp {
    /// 📷️ Copies the persisted state through the one instantiation of the generic store accessor that this crate owns, so the test targets that mount this harness call a compiled function instead of re-instantiating the generic app once each.
    pub fn snapshot(&self) -> Result<<EditorApp<Process3dPlayApp> as semio_plugin::ArtifactApp>::Snapshot, Fault> {
        self.0.snapshot()
    }

    /// 🧮️ Whether typed operations are still pending, answered by the instantiation of the generic app that this crate owns.
    pub fn has_pending_typed_operations(&self) -> bool {
        PluginApp::has_pending_typed_operations(&self.0)
    }

    /// 🧮️ Whether the maintenance terminal is empty, answered by the instantiation of the generic app that this crate owns.
    pub fn maintenance_terminal_is_empty(&self) -> bool {
        PluginApp::maintenance_terminal_is_empty(&self.0)
    }

    /// 🧮️ Whether the close terminal is empty, answered by the instantiation of the generic app that this crate owns.
    pub fn close_terminal_is_empty(&self) -> bool {
        PluginApp::close_terminal_is_empty(&self.0)
    }

    /// 🧮️ The artifact generation now, answered by the instantiation of the generic app that this crate owns.
    pub fn artifact_generation_now(&self) -> semio_framework_job::Generation {
        self.0.artifact_generation_now()
    }

    /// 🧹️ Closes the registered app through its exact retained close state machine under the scope's original caller; closing a closed app is a no-op.
    pub fn close_fixture(&mut self) {
        close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
    }
}

impl std::ops::Deref for Process3dApp {
    type Target = Process3dRawApp;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Process3dApp {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Drop for Process3dApp {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            self.close_fixture();
        }
    }
}

/// ✏️ Adapts `create_process3d_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
/// examples }` shape `artifact_app_laws::assert_declared_actions_bridge_to_commands`/`new_app_with_registry`
/// still expect — framework test context gap, not modifiable here (`🧰️framework/**` is outside this
/// packet's lease).
pub fn process3d_app_manifest_for_tests() -> semio_plugin::App {
    semio_plugin::App { definition: create_process3d_app(), examples: Vec::new() }
}


/// 🧪️ A bare app instance — no `AppActionRegistry`, so undeclared internal commands dispatch freely.

/// 🧪 Seeds wood/metal contribution catalogs so panel tests can install machines without the host.
fn seed_domain_catalog_contributions(app: &mut Process3dApp) {
    use semio_s_artifact_process_process3d_model::snapshot::{Capability, CapabilityDuration, CapabilityParameter, CapabilityRule, CatalogText, Comparison, DiscOrientation, MeasureRecipe, ParameterUnit, RuleOperand, RuleSeverity, StockQuantity, WorkshopMachine};
    use semio_framework::{ProgramContributionEntry, TopicContribution};
    fn text(en: &str, de: &str) -> CatalogText {
        CatalogText::new(en, de)
    }
    fn param(id: &str, en: &str, de: &str, value: f64) -> CapabilityParameter {
        CapabilityParameter { id: id.into(), label: text(en, de), value, unit: ParameterUnit::Length, min: 0.001, max: 5.0, step: 0.001 }
    }
    fn fits(id: &str, quantity: StockQuantity, parameter: &str) -> CapabilityRule {
        CapabilityRule { id: id.into(), left: RuleOperand::Stock { quantity }, comparison: Comparison::AtMost, right: RuleOperand::Parameter { id: parameter.into() }, factor: 1.0, margin: 0.0, severity: RuleSeverity::Error, message: text("Stock exceeds the machine limit", "Das Werkstück überschreitet die Maschinengrenze") }
    }
    fn crosscut(id: &str, en: &str, de: &str, parameters: Vec<CapabilityParameter>, rules: Vec<CapabilityRule>) -> Capability {
        Capability {
            id: id.into(),
            label: text(en, de),
            description: text("Cuts across the stock.", "Schneidet quer durch das Werkstück."),
            icon_id: "scissors".into(),
            recipe: MeasureRecipe::DiscCut { diameter: "bladeDiameter".into(), kerf: "kerf".into(), orientation: DiscOrientation::default() },
            parameters,
            rules,
            duration: CapabilityDuration { setup_seconds: 2.0, seconds_per_cubic_meter: 120.0 },
        }
    }
    fn machine(id: &str, en: &str, de: &str, capabilities: Vec<Capability>) -> WorkshopMachine {
        WorkshopMachine { id: id.into(), label: text(en, de), description: text("A saw.", "Eine Säge."), icon_id: "scissors".into(), catalog_id: None, capabilities }
    }
    let wood_machines = vec![
        machine("circularSaw", "Circular Saw", "Kreissäge", vec![crosscut("crosscut", "Crosscut", "Querschnitt", vec![param("bladeDiameter", "Blade Diameter", "Sägeblattdurchmesser", 0.184), param("kerf", "Kerf", "Schnittfuge", 0.002), param("maxCutDepth", "Max Cut Depth", "Max. Schnitttiefe", 0.065)], vec![fits("depth", StockQuantity::Height, "maxCutDepth")])]),
        machine("tableSaw", "Table Saw", "Tischkreissäge", vec![crosscut("rip", "Rip", "Längsschnitt", vec![param("bladeDiameter", "Blade Diameter", "Sägeblattdurchmesser", 0.315), param("kerf", "Kerf", "Schnittfuge", 0.0032), param("maxCutDepth", "Max Cut Depth", "Max. Schnitttiefe", 0.102), param("fenceWidth", "Fence Width", "Anschlagbreite", 0.8)], vec![fits("depth", StockQuantity::Height, "maxCutDepth"), fits("width", StockQuantity::Width, "fenceWidth")])]),
    ];
    let metal_machines = vec![machine("chopSaw", "Chop Saw", "Kappsäge", vec![crosscut("crosscut", "Crosscut", "Querschnitt", vec![param("bladeDiameter", "Blade Diameter", "Sägeblattdurchmesser", 0.35), param("kerf", "Kerf", "Schnittfuge", 0.002), param("maxCutDepth", "Max Cut Depth", "Max. Schnitttiefe", 0.12)], vec![])])];
    let label = |en: &str, de: &str| DslValue::object([("en".to_string(), DslValue::String(en.to_string())), ("de".to_string(), DslValue::String(de.to_string()))]);
    let entries = vec![
        ProgramContributionEntry {
            plugin_id: "process-wood".into(),
            topic_contribution: Some(TopicContribution::new(
                "process.machines",
                DslValue::object([
                    ("appId".to_string(), DslValue::String("process3d-play".to_string())),
                    ("moduleId".to_string(), DslValue::String("wood".to_string())),
                    ("label".to_string(), label("Wood", "Holz")),
                    ("iconId".to_string(), DslValue::String("beam".to_string())),
                    ("machinesJson".to_string(), DslValue::String(semio_framework_pack_json::to_json_string(&wood_machines))),
                ]),
            )),
        },
        ProgramContributionEntry {
            plugin_id: "process-metal".into(),
            topic_contribution: Some(TopicContribution::new(
                "process.machines",
                DslValue::object([
                    ("appId".to_string(), DslValue::String("process3d-play".to_string())),
                    ("moduleId".to_string(), DslValue::String("metal".to_string())),
                    ("label".to_string(), label("Metal", "Metall")),
                    ("iconId".to_string(), DslValue::String("wrench".to_string())),
                    ("machinesJson".to_string(), DslValue::String(semio_framework_pack_json::to_json_string(&metal_machines))),
                ]),
            )),
        },
    ];
    let json = semio_framework_pack_json::to_json_string(&entries);
    install_contributions(app, json);
}

/// 🏛️ Installs a host contribution pack through the editor's addressed app command.
pub fn install_contributions(app: &mut Process3dApp, json: String) -> semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt {
    install_host_configuration(app, "setContributions", DslValue::object([("json".into(), DslValue::String(json))]))
}

/// 📬️ Publishes one addressed host configuration command and consumes its acknowledged result.
pub fn install_host_configuration(app: &mut Process3dApp, command_id: &str, args: DslValue) -> semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt {
    host_configuration_command(app, command_id, args).expect("the addressed host configuration command settles");
    let cx = app.1.cx();
    semio_plugin::artifact_app_laws::fixture_renew_turn(cx, semio_plugin::artifact_app_laws::OriginalFixtureCaller::turn_fuel(), cx.original_turn_ceiling().0).expect("fund the contribution publication turn");
    settle(app)
}

/// ⏳️ Advances the registered publication by one real mounted turn, optionally forcing a deadline.
pub fn advance_host_publication_turn(
    app: &mut Process3dApp,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,
    interrupt: bool,
) -> (semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt, bool) {
    let mut run=|cx:&mut semio_framework_job::StepContext<'_>| {
        let (receipt,_,complete)=::semio_framework_async::poll::resolve_ready(
            semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(
                &mut app.0,meta("local").instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,identity,cx,1,
            )
        ).expect("advance the real mounted publication");
        (receipt,complete)
    };
    if interrupt {app.1.with_deadline_after_clock_reads(0,run)} else {run(app.1.cx())}
}

/// 🏛️ Dispatches the editor's addressed host-configuration command with `args` under its actual decoder recipient, answering its refusal unretired.
pub fn contributions_command(app: &mut Process3dApp, args: DslValue) -> Result<InvocationResult, semio_framework_job::OriginalTurnFailure> {
    host_configuration_command(app, "setContributions", args)
}

pub fn host_configuration_command(app: &mut Process3dApp, command_id: &str, args: DslValue) -> Result<InvocationResult, semio_framework_job::OriginalTurnFailure> {
    use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};
    use semio_plugin::artifact_app_laws::{dispatch_fixture_command, fixture_renew_turn, OriginalFixtureCaller};

    let cx = app.1.cx();
    let grant = cx.original_turn_ceiling().0;
    let fuel = OriginalFixtureCaller::turn_fuel();
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        if cx.native_receiving_identity().is_some() {
            break;
        }
        fixture_renew_turn(cx, fuel, grant).expect("fund the contribution decoder turn");
        let mut outcome = None;
        cx.with_native_receiving(&mut outcome, |_, _| Ok(())).expect("admit the original contribution decoder");
        if let Some(outcome) = outcome {
            assert!(outcome.source_refusal.is_none() && outcome.call.is_ok(), "the original contribution decoder opens");
        }
    }
    assert!(cx.native_receiving_identity().is_some(), "the host command has its actual decoder recipient");
    fixture_renew_turn(cx, fuel, grant).expect("fund the addressed host command turn");
    let address = CommandAddress {
        owner: CommandOwnerAddress::App { plugin_id: "process".into(), app_id: semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_CONTROLLER_ID.into() },
        command_id: command_id.into(),
    };
    ::semio_framework_async::poll::resolve_ready(dispatch_fixture_command(
        &mut app.0, &address, Some(args), None, &meta("local"),
        &mut semio_plugin::artifact_app_laws::fixture_identity(), cx,
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close,
    ))
}

/// 🧪️ Every test context app is wired to the real manifest registry. The registry-less `new_app` path
/// leaves `AppActionRegistry::{actions, app_commands, mode_commands}` empty, so
/// `migrated_tool_ids()` (`🔌️plugin/🦀️.rs:12058`) returns NOTHING and `tool_job_registration`
/// (`:19140`) rejects every one of this app's proof rows with `interactive-job.catalog-authority` —
/// an app that declares tool proofs at all cannot be constructed without its manifest.
pub fn app() -> Process3dApp {
    app_with_registry()
}

/// 🧪️ A registry-backed app with NOTHING dispatched into it — no seeded contribution catalogs, so
/// its artifact generation is still the genesis one. Publication-authority admission is keyed on
/// that generation, so a test that swaps a production envelope must start from here; seeding first
/// bumps the generation and the decode comes back `Fault` instead of `Ready`.
pub fn unseeded_app_with_registry() -> Process3dApp {
    let scope = OriginalFixtureScope::admit();
    let mut app = ::semio_framework_async::poll::resolve_ready(new_app_with_registry_and_members::<EditorApp<Process3dPlayApp>, Process3dFixtureMembers>(process3d_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()));
    ::semio_framework_async::poll::resolve_ready(PluginApp::bind_instance_id(&mut app, meta("local").instance_id));
    Process3dApp(app, scope, semio_plugin::artifact_app_laws::FixtureUiArena::admit())
}

/// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline.
pub fn app_with_registry() -> Process3dApp {
    let scope = OriginalFixtureScope::admit();
    let mut app = ::semio_framework_async::poll::resolve_ready(new_app_with_registry_and_members::<EditorApp<Process3dPlayApp>, Process3dFixtureMembers>(process3d_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()));
    ::semio_framework_async::poll::resolve_ready(PluginApp::bind_instance_id(&mut app, meta("local").instance_id));
    let mut app = Process3dApp(app, scope, semio_plugin::artifact_app_laws::FixtureUiArena::admit());
    seed_domain_catalog_contributions(&mut app);
    app
}

pub fn dispatch(app: &mut Process3dApp, command: Process3dCommand) -> InvocationResult {
    dispatch_with_utility(app, command, PROCESS3D_DEFAULT_UTILITY)
}

/// 🪚️ An addressed cut using the starter document's installed geometry saw.
pub fn add_fitting_step(position: Option<[f64; 3]>) -> Process3dCommand {
    Process3dCommand::AddStep(add_step::AddStep { machine_id: "saw".into(), capability_id: "cut".into(), position })
}

/// 🛠️ Installs a machine from a catalog seeded into the fixture.
pub fn install_catalog_machine(app: &mut Process3dApp, catalog_id: &str, machine_id: &str) {
    let (_, receipt) = settled_dispatch(app, Process3dCommand::AddWorkshopMachine(add_workshop_machine::AddWorkshopMachine { catalog_id: catalog_id.into(), machine_id: machine_id.into() }));
    assert!(published_a_document_mutation(&receipt), "installing {catalog_id}/{machine_id} must publish a document mutation");
}

pub fn dispatch_with_utility(app: &mut Process3dApp, command: Process3dCommand, active_utility_id: &str) -> InvocationResult {
    settled_dispatch_with_utility(app, command, active_utility_id).0
}

/// 🏁️ The settling dispatch. This app is MOUNTED (`bind_instance_id`), so a migrated command is
/// answered BEFORE its retained operation publishes: without driving the publication home the
/// document never changes, `snapshot()` stays stale, and — because the store still owes a
/// publication — the app can never reach the terminal-empty shallow shell [`Process3dApp::drop`]
/// drains for. The settled receipt's effects are folded into the answer, since either surface may
/// be the one carrying a `LoadDocument`; its `lanes` are the observable proof that a command wrote
/// a store (`InvocationResult.mutations` is empty by construction on this path).
pub fn settled_dispatch(app: &mut Process3dApp, command: Process3dCommand) -> (InvocationResult, semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt) {
    settled_dispatch_with_utility(app, command, PROCESS3D_DEFAULT_UTILITY)
}

pub fn settled_dispatch_with_utility(app: &mut Process3dApp, command: Process3dCommand, active_utility_id: &str) -> (InvocationResult, semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt) {
    settled_dispatch_with_optional_utility(app, command, Some(active_utility_id))
}

/// 🧭️ Dispatches against the exact optional host utility slot.
pub fn settled_dispatch_with_optional_utility(app: &mut Process3dApp, command: Process3dCommand, active_utility_id: Option<&str>) -> (InvocationResult, semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt) {
    let mut view_state = main_window_view();
    view_state.active_utility_id = active_utility_id.map(str::to_owned);
    let action_meta = ActionMeta { view_state: Some(std::sync::Arc::new(view_state)), ..meta("local") };
    let mut result = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action_meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).expect("dispatch");
    let receipt = settle(app);
    result.requested_effects.extend(receipt.effects.iter().cloned());
    (result, receipt)
}

pub fn action(app: &mut Process3dApp, action: &str, args: Option<&DslValue>) -> InvocationResult {
    settled_action(app, action, args).0
}

/// 🏁️ The settling action bridge — same reason as [`settled_dispatch`]: the host verb's retained
/// operation publishes after the call answers.
pub fn settled_action(app: &mut Process3dApp, action: &str, args: Option<&DslValue>) -> (InvocationResult, semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt) {
    use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};
    use semio_plugin::artifact_app_laws::{dispatch_fixture_command, OriginalFixtureCaller};

    let metadata = meta("local");
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
    let admitted = if create_process3d_app().commands.iter().any(|command| command.id == action) {
        let address = CommandAddress {
            owner: CommandOwnerAddress::App { plugin_id: "process".into(), app_id: semio_s_artifact_process_process3d_kit::PROCESS_3D_PLAY_CONTROLLER_ID.into() },
            command_id: action.into(),
        };
        let cx = app.1.cx();
        semio_framework_job::testkit::issue_initiating_event(cx, OriginalFixtureCaller::event_stock()).expect("fund the command event");
        ::semio_framework_async::poll::resolve_ready(dispatch_fixture_command(&mut app.0, &address, args.cloned(), None, &metadata, &mut identity, cx, close))
    } else {
        ::semio_framework_async::poll::resolve_ready(dispatch_fixture_action(&mut app.0, action, args.cloned(), &metadata, &mut identity, app.1.cx(), close))
    }.expect("dispatch the declared editor verb");
    let mut result = ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx())).expect("settle the framework-reserved admission");
    let receipt = settle(app);
    result.requested_effects.extend(receipt.effects.iter().cloned());
    (result, receipt)
}

/// 🏁️ Drives every pending typed operation of the bound instance to its publication, the way the
/// plugin host's continuation does.
pub fn settle(app: &mut Process3dApp) -> semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt {
    ::semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())).expect("settle the typed operation")
}

/// 🧾️ Whether a settled publication reached the DOCUMENT lane — the mounted app's observable
/// "this command wrote an in-history mutation".
pub fn published_a_document_mutation(receipt: &semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt) -> bool {
    receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact)
}

/// 🧩️ A `BuiltNode` carries retained page children, so the rendered tree is projected through the
/// fixture transport rather than serialized directly — a bare `serde_json::to_string(&tree.root)`
/// now fails with `BuiltChildren requires retained page transport`.
pub fn render(app: &mut Process3dApp, body_key: &str) -> String {
    render_with_view(app, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))
}

/// 🌳️ Projects the first visible rows of the requested open tree sections.
pub fn render_open(app: &mut Process3dApp, body_key: &str, sections: &[&str]) -> String {
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.tree_windows = sections.iter().map(|section| semio_plugin::TreeWindowRequest { body_key: body_key.into(), node_key: (*section).into(), open: Some(true), offset: 0, rows: semio_plugin::TREE_WINDOW_DEFAULT_ROWS }).collect();
    render_with_view(app, body_key, &view)
}

/// 🪟️ Renders one body against a host view state — the seam every tree-window law drives, since
/// `ViewModel.tree_windows` is the ONLY way a caller states which containers are open and which
/// rows the viewport holds.
pub fn render_with_view(app: &mut Process3dApp, body_key: &str, view_state: &ViewModel) -> String {
    ::semio_framework_async::poll::resolve_ready(render_registered_fixture_app(&mut app.0, body_key, view_state, app.1.cx())).expect("render projection")
}

/// 🪟️ The host's own view state for the single main window. `VcsArtifactApp::window_measures`
/// projects ONE entry per declared window INSTANCE (`ViewModel.window_instances`) and keys the
/// answer by that instance id — a default, instance-less view therefore answers an EMPTY map no
/// matter what `ArtifactEditor::window_measures` returns.
pub fn main_window_view() -> ViewModel {
    ViewModel {
        window_id: Some(workpiece::PROCESS_3D_PLAY_WINDOW_MAIN.into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: workpiece::PROCESS_3D_PLAY_WINDOW_MAIN.into(), window_kind_id: workpiece::PROCESS_3D_PLAY_WINDOW_MAIN.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    }
}

pub fn main_window_measures(app: &mut Process3dApp) -> Vec<WindowMeasure> {
    ::semio_framework_async::poll::resolve_ready(app.window_measures(&main_window_view())).get(workpiece::PROCESS_3D_PLAY_WINDOW_MAIN).cloned().expect("main window measures")
}

/// 🧩️ A demonstrator-shaped contribution pack built from the four domain model catalogs, plus
/// foreign entries for the other consumed topics. Descriptor delivery is tested separately.
pub fn demonstrator_contributions_pack() -> String {
    let mut entries: Vec<semio_framework::ProgramContributionEntry> = Vec::new();
    let catalogs: Vec<semio_s_artifact_process_process3d_model::snapshot::MachineCatalogs> = vec![semio_s_artifact_process_process3d_model::wood_catalog().into(), semio_s_artifact_process_process3d_model::concrete_catalog().into(), semio_s_artifact_process_process3d_model::metal_catalog().into(), semio_s_artifact_process_process3d_model::robotic_catalog().into()];
    for catalog in catalogs {
        entries.push(semio_framework::ProgramContributionEntry {
            plugin_id: format!("process-extension-{}", catalog.catalog_id()),
            topic_contribution: Some(semio_framework::TopicContribution::new(
                "process.machines",
                semio_framework::DslValue::object([
                    ("appId".to_string(), semio_framework::DslValue::String(PROCESS_3D_PLAY_APP_ID.to_string())),
                    ("moduleId".to_string(), semio_framework::DslValue::String(catalog.catalog_id().to_string())),
                    ("label".to_string(), semio_framework::DslValue::String(catalog.label().to_string())),
                    ("iconId".to_string(), semio_framework::DslValue::String(catalog.icon_id().to_string())),
                    ("machinesJson".to_string(), semio_framework::DslValue::String(semio_framework_pack_json::to_json_string(&catalog.machines()))),
                ]),
            )),
        });
    }
    for (plugin, topic, app) in [
        ("cad-extension-aec-building", "cad.computer", "s.cad.cad@1/*#editor"),
        ("cad-extension-spatial-shape", "cad.computer", "s.cad.cad@1/*#editor"),
        ("sourcing-module-beams", "sourcing.module", "sourcing-curation"),
    ] {
        entries.push(semio_framework::ProgramContributionEntry {
            plugin_id: plugin.to_string(),
            topic_contribution: Some(semio_framework::TopicContribution::new(
                topic,
                semio_framework::DslValue::object([
                    ("appId".to_string(), semio_framework::DslValue::String(app.to_string())),
                    ("moduleId".to_string(), semio_framework::DslValue::String(plugin.to_string())),
                ]),
            )),
        });
    }
    semio_framework_pack_json::to_json_string(&entries)
}
