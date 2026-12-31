//! 🪢️ A nest run through the mounted editor, shared by both nest artifacts: load, start, place, finalize, the layout is
//! ONE history entry, undo takes it back and redo restores it.

use semio_plugin::artifact_app_laws as laws;
use semio_plugin::PluginApp as _;

/// 🧾️ What one artifact hands the run.
pub struct NestAppRun<A: semio_plugin::ArtifactApp> {
    pub manifest: fn() -> semio_plugin::App,
    pub window: &'static str,
    pub window_kind: &'static str,
    pub load: A::Command,
    pub start: A::Command,
    pub placed: fn(&A::Snapshot) -> usize,
    pub expected: usize,
}

/// 🔢️ Turns the run stays unchanged before its layout counts as settled.
const SETTLED_TURNS: usize = 64;

struct Mounted<A: semio_plugin::ArtifactApp> {
    scope: laws::OriginalFixtureScope,
    app: Box<semio_plugin::VcsArtifactApp<A>>,
    meta: semio_plugin::ActionMeta,
    refusals: Vec<String>,
}

impl<A> Mounted<A>
where
    A: semio_plugin::ArtifactApp + Default,
    A::Command: semio_framework_value::ToValue,
    A::Snapshot: Clone + PartialEq + std::fmt::Debug,
{
    fn document(&self) -> A::Snapshot {
        self.app.snapshot().expect("document")
    }

    /// 🖥️ One plugin-host turn, including the tool-run actions the run asks for.
    async fn turn(&mut self) {
        let (app, meta, cx) = (&mut self.app, &self.meta, self.scope.cx());
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        laws::fixture_next_host_turn(cx).expect("fresh host turn");
        let stock = laws::OriginalFixtureCaller::event_stock();
        if cx.original_total_retained_grant().maximum_copy_bytes <= stock.maximum_copy_bytes / 4 {
            laws::fixture_succeed_event_stock(cx, stock).expect("successor event stock");
            laws::fixture_next_host_turn(cx).expect("funded host turn");
        }
        let mut receipts = Vec::new();
        laws::retain_original_ownership_receipts(&mut **app, policy, &mut receipts).expect("host receipts");
        app.maintenance_step(cx, policy.maintenance).expect("maintenance grant");
        laws::retain_original_ownership_receipts(&mut **app, policy, &mut receipts).expect("maintenance receipts");
        laws::fixture_next_host_turn(cx).expect("publication grant");
        let grant = cx.retained_grant().restricted_by(policy.preparation);
        laws::fixture_renew_turn(cx, laws::OriginalFixtureCaller::turn_fuel(), grant).expect("publication turn");
        app.advance_typed_operation_publication(&mut laws::fixture_identity(), cx).await.unwrap_or_else(|fault| panic!("driver turn faulted: {fault:?}"));
        laws::retain_original_ownership_receipts(&mut **app, policy, &mut receipts).expect("publication receipts");
        laws::fixture_next_host_turn(cx).expect("page turn");
        while let Some(mut page) = laws::take_fixture_result_page(&mut **app, meta.instance_id, policy.preparation, cx).expect("result page") {
            if page.lane == semio_plugin::app::TypedOperationResultLane::Fault {
                self.refusals.push(String::from_utf8_lossy(page.bytes()).into_owned());
            }
            let token = laws::close_fixture_result_page(&mut page, policy.close, cx).expect("close result page");
            assert!(app.acknowledge_typed_operation_result(token).expect("result ack"), "the exact result ack is admitted");
        }
        let mut effects = app.pending_effects(None, cx).await.expect("pending effects").unwrap_or_default();
        while let Some(effect) = app.take_typed_operation_effect() {
            effects.push(effect);
        }
        while app.take_typed_operation_event().is_some() {}
        while app.take_typed_operation_ui_scope().is_some() {}
        while app.take_typed_operation_completion().await.expect("completion").is_some() {}
        while app.take_local_interaction_query_reply().is_some() {}
        for effect in effects {
            if let semio_plugin::Effect::DispatchAction { action, args, .. } = effect {
                if semio_plugin::is_tool_run_action_id(&action) {
                    Box::pin(laws::dispatch_fixture_action(&mut **app, &action, args.clone(), meta, &mut laws::fixture_identity(), cx, policy.close)).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
                }
            }
        }
    }

    async fn until(&mut self, what: &str, mut done: impl FnMut(&Self) -> bool) {
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            assert!(self.refusals.is_empty(), "{what}: refused {:?}", self.refusals);
            if done(self) {
                return;
            }
            self.turn().await;
        }
        panic!("{what} never happened; run {:?}", self.app.tool_run_presence());
    }

    async fn act(&mut self, action: &str) {
        let close = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
        laws::dispatch_fixture_action(&mut *self.app, action, None, &self.meta, &mut laws::fixture_identity(), self.scope.cx(), close).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    }

    async fn history(&mut self, verb: &str) {
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        laws::settle_history_verb_as(&mut *self.app, verb, &self.meta, self.meta.instance_id, policy, &mut laws::fixture_identity(), self.scope.cx()).await;
    }
}

/// 🪢️ Drives the whole run and checks its one history entry. `instance` keeps the process-wide run state of parallel tests apart.
pub async fn assert_run_is_one_history_entry<A>(run: NestAppRun<A>, instance: u32)
where
    A: semio_plugin::ArtifactApp + Default,
    A::Command: semio_framework_value::ToValue,
    A::Snapshot: Clone + PartialEq + std::fmt::Debug,
{
    let mut scope = laws::OriginalFixtureScope::admit();
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut app = Box::new(laws::new_app_with_registry::<A>(run.manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut laws::fixture_identity()).await);
    app.bind_instance_id(instance).await;
    let view = semio_plugin::ViewModel { window_instances: vec![semio_plugin::ViewWindowInstance { id: run.window.into(), window_kind_id: run.window_kind.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }.for_window_instance(run.window).expect("the window belongs to the app");
    let meta = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(view)), instance_id: instance, ..laws::meta("local") };
    laws::dispatch_original_fixture_command(&mut *app, &run.load, &meta, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("the document loads");
    laws::settle_registered_typed_operation(&mut *app, instance, policy, &mut laws::fixture_identity(), scope.cx()).await.expect("the document publishes");
    let mut mounted = Mounted { scope, app, meta, refusals: Vec::new() };
    let loaded = mounted.document();

    laws::dispatch_original_fixture_command(&mut *mounted.app, &run.start, &mounted.meta, policy, &mut laws::fixture_identity(), mounted.scope.cx()).await.expect("the nest command is admitted");
    let (mut last, mut unchanged) = (0, 0);
    mounted
        .until("a settled layout", |mounted| {
            let completed = mounted.app.tool_run_presence().map_or(0, |presence| presence.completed);
            unchanged = if completed == last { unchanged + 1 } else { 0 };
            last = completed;
            completed >= run.expected as u64 && unchanged >= SETTLED_TURNS
        })
        .await;
    assert_eq!(mounted.document(), loaded, "a running run leaves the document alone");

    mounted.act(semio_framework_tool_run::TOOL_RUN_FINALIZE_ACTION_ID).await;
    mounted.until("the finalized layout", |mounted| mounted.document() != loaded).await;
    for _ in 0..SETTLED_TURNS {
        mounted.turn().await;
    }
    assert!(mounted.refusals.is_empty(), "refused: {:?}", mounted.refusals);
    let accepted = mounted.document();
    assert_eq!((run.placed)(&accepted), run.expected, "the document holds the whole layout");

    mounted.history("undo").await;
    assert_eq!(mounted.document(), loaded, "one undo takes back the whole layout");
    mounted.history("redo").await;
    assert_eq!(mounted.document(), accepted, "one redo restores it");
}
