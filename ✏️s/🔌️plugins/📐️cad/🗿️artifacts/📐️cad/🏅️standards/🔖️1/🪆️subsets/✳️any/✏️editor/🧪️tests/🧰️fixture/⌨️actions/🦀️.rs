//! ⌨️ The cad action fixture library: the action/command dispatch drivers, the reserved-admission settlement, the registered app constructor, the store-constructor and close drivers and the declared-action bridge law, instantiated ONCE for `EditorApp<CadPlayApp>` behind non-generic `#[inline(never)]` functions with boxed futures. Split from the dispatch fixture so that each library stays under the memory ceiling.
#![recursion_limit = "256"]

use semio_plugin::{ActionMeta, EditorApp};
use semio_s_artifact_cad_cad_editor::CadPlayApp;
use semio_s_artifact_cad_cad_editor_fixture_dispatch::{cad_app_manifest_for_tests, CadApp, Erased};

type Identity<'a> = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'a>;
type Cx<'a> = semio_framework_job::StepContext<'a>;
type Turn<'a> = Erased<'a, Result<semio_framework::kernel::InvocationResult, semio_framework_job::OriginalTurnFailure>>;

/// 🎬️ [`semio_plugin::artifact_app_laws::dispatch_fixture_action`] for the cad app, instantiated once here.
#[inline(never)]
pub fn dispatch_fixture_action<'a>(app: &'a mut CadApp, action: &'a str, args: Option<semio_framework_value::DslValue>, meta: &'a ActionMeta, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>, close_loan: semio_framework_job::RetainedCloneGrant) -> Turn<'a> {
    Box::pin(semio_plugin::artifact_app_laws::dispatch_fixture_action(app, action, args, meta, identity, cx, close_loan))
}

/// 🏷️ [`semio_plugin::artifact_app_laws::dispatch_fixture_command`] for the cad app, instantiated once here.
#[inline(never)]
pub fn dispatch_fixture_command<'a>(app: &'a mut CadApp, address: &'a semio_framework::manifest::CommandAddress, args: Option<semio_framework_value::DslValue>, active_mode: Option<&'a str>, meta: &'a ActionMeta, identity: &'a mut Identity<'_>, cx: &'a mut Cx<'_>, close_loan: semio_framework_job::RetainedCloneGrant) -> Turn<'a> {
    Box::pin(semio_plugin::artifact_app_laws::dispatch_fixture_command(app, address, args, active_mode, meta, identity, cx, close_loan))
}

/// 🤝️ [`semio_plugin::artifact_app_laws::settle_framework_reserved_admission`] for the cad app, instantiated once here.
#[inline(never)]
pub fn settle_framework_reserved_admission<'a>(app: &'a mut CadApp, admitted: semio_framework::kernel::InvocationResult, cx: &'a mut Cx<'_>) -> Turn<'a> {
    Box::pin(semio_plugin::artifact_app_laws::settle_framework_reserved_admission(app, admitted, cx))
}

/// 🏗️ A registered, owner-fixed cad app under `mounted_policy`, built from the test manifest and not yet bound to an instance.
#[inline(never)]
pub fn new_registered_app<'a>(mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &'a mut Identity<'_>) -> Erased<'a, CadApp> {
    Box::pin(semio_plugin::artifact_app_laws::new_app_with_registry_and_members::<EditorApp<CadPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(cad_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), mounted_policy, identity))
}

/// 🧰️ [`semio_plugin::artifact_app_laws::settle_store_constructor`] for the cad app, instantiated once here.
#[inline(never)]
pub fn settle_store_constructor(app: &mut CadApp, mounted_policy: semio_plugin::MountedOwnerPolicyV1) {
    drop(semio_plugin::artifact_app_laws::settle_store_constructor(app, mounted_policy));
}

/// 🔚️ [`semio_plugin::artifact_app_laws::close_registered_fixture_app`] for the cad app, instantiated once here.
#[inline(never)]
pub fn close_registered_fixture_app(app: &mut CadApp, mounted_policy: semio_plugin::MountedOwnerPolicyV1, cx: &mut Cx<'_>) -> Result<(), String> {
    semio_plugin::artifact_app_laws::close_registered_fixture_app(app, mounted_policy, cx).map(drop).map_err(|failure| format!("{failure:?}"))
}

/// 🌉️ [`semio_plugin::artifact_app_laws::assert_declared_actions_bridge_to_commands`] for the cad app, instantiated once here.
#[inline(never)]
pub fn assert_declared_actions_bridge_to_commands() -> Erased<'static, ()> {
    Box::pin(semio_plugin::artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<CadPlayApp>>(cad_app_manifest_for_tests))
}
