//! 🎟️ Drives native Procedural lifecycle tests through the same guest entry as the shard worker.

use semio_framework::kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt, ActorInstanceLifetime, Budget, Event, OriginalActorTurnWork, RetainedTurnInput, TurnResult};
use semio_os_kernel::os_store::text_format::ArtifactTextFiles;
use semio_plugin::artifact_app_laws::{FixtureUiArena, OriginalFixtureCaller, OriginalFixtureScope, fixture_identity, plugin_load_document_text};
use semio_plugin::plugin_runtime::{PluginRuntime, plugin_document_text, plugin_render};
use semio_plugin::reactor_turn_laws::{ReactorTurnState, poll_kernel};
use semio_plugin::{ArtifactEditor, ViewModel, ViewWindowInstance};
use semio_s_artifact_procedural_2d_editor::Generation2dPlayApp;
use std::pin::Pin;

pub type ProceduralRuntime = PluginRuntime<semio_hub_procedural::ProceduralApps>;

/// 🪪️ Admits native test instances with the same mounted owner policy as the component.
pub fn interactive_runtime() -> ProceduralRuntime {
    ProceduralRuntime::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT)
        .expect("Procedural interactive mounted owner policy")
}

pub enum PreviewExample<'a> {
    Generation2dDemo,
    Generation3d(&'a str),
}

/// 🧵️ Isolates guest registries and gives native reactor futures enough stack for composition.
pub fn on_guest_thread<R: Send + 'static>(name: &str, run: impl FnOnce() -> R + Send + 'static) -> R {
    std::thread::Builder::new().name(name.into()).stack_size(256 * 1024 * 1024).spawn(run).expect("native guest test thread").join().expect("native guest test completed")
}

pub struct Guest {
    pub runtime: ProceduralRuntime,
    state: Pin<Box<ReactorTurnState>>,
    host: OriginalFixtureCaller,
    pending_event: Option<Event>,
}

impl Guest {
    pub fn admit(runtime: ProceduralRuntime) -> Self {
        thread_local! { static ARENA: FixtureUiArena = FixtureUiArena::admit(); }
        ARENA.with(|_| ());
        Self { runtime, state: Box::pin(ReactorTurnState::new()), host: OriginalFixtureCaller::admit().expect("native Procedural fixture caller"), pending_event: None }
    }

    pub fn poll(&mut self, event: Option<Event>) -> TurnResult {
        self.poll_measured(event).0
    }

    pub fn poll_measured(&mut self, event: Option<Event>) -> (TurnResult, u64) {
        if let Some(event) = event {
            assert!(self.pending_event.is_none(), "prior fixture event is still pending");
            self.pending_event = Some(event);
        }
        self.host
            .host_turn(|cx| {
                if cx.original_source_epoch().is_none() {
                    cx.bind_original_source_epoch(1).expect("fixture binds its source epoch");
                }
                let retained = RetainedTurnInput {
                    operation: cx.operation().0,
                    generation: cx.generation().0,
                    epoch: cx.original_source_epoch().expect("fixture source epoch"),
                    work: OriginalActorTurnWork { clock_binding: cx.original_clock_binding().expect("fixture source clock"), absolute_deadline_us: cx.original_absolute_deadline_us(), fuel: cx.fuel_remaining() },
                    grant: cx.retained_grant(),
                };
                let budget = Budget::from_retained(retained, 64, 16, 1 << 20, 64);
                let started = std::time::Instant::now();
                let result = semio_framework_async::poll::resolve_ready(poll_kernel(&self.runtime, self.state.as_ref(), &mut self.pending_event, &mut None, None, budget, &mut fixture_identity(), cx))?;
                Ok((result, started.elapsed().as_micros() as u64))
            })
            .expect("one native Procedural guest turn")
    }

    /// 📬️ Offers one event and keeps polling until the reactor takes custody.
    pub fn send(&mut self, event: Event) -> TurnResult {
        let mut result = self.poll(Some(event));
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            if self.pending_event.is_none() {
                return result;
            }
            result = self.poll(None);
        }
        assert!(self.pending_event.is_none(), "reactor never admitted the fixture event");
        result
    }

    /// 📄️ Loads an authored document and completes its preview renders before measuring idle or close.
    pub async fn arm_preview(&mut self, instance: u32, example: PreviewExample<'_>, renders: usize, scope: &mut OriginalFixtureScope) {
        let ops = self.settled_document_text(instance).await.ops;
        let mut identity = fixture_identity();
        let (loaded, window_kind, body) = match example {
            PreviewExample::Generation2dDemo => {
                let dsl = Generation2dPlayApp::examples().into_iter().find(|source| source.id() == "demo").expect("generation2d demo").document();
                let files = ArtifactTextFiles { dsl, ops };
                let loaded = plugin_load_document_text::<_, <Generation2dPlayApp as ArtifactEditor>::Snapshot, <Generation2dPlayApp as ArtifactEditor>::Mutation>(&self.runtime, instance, &files, &mut identity, scope.cx()).await;
                (loaded, "generation2d-preview", "generation2d.play.preview")
            }
            PreviewExample::Generation3d(dsl) => {
                let files = ArtifactTextFiles { dsl: dsl.into(), ops };
                let loaded =
                    plugin_load_document_text::<_, semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot, semio_s_artifact_procedural_3d_mutations::Generation3dMutation>(&self.runtime, instance, &files, &mut identity, scope.cx())
                        .await;
                (loaded, "procedural-preview", "procedural.play.preview")
            }
        };
        if let Err(failure) = loaded {
            let diagnostic = format!("{failure:?}");
            scope.retire_failure(failure);
            panic!("Procedural preview document failed to load: {diagnostic}");
        }
        let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        let window_id = "procedural-native-preview";
        view.window_id = Some(window_id.into());
        view.window_instances = vec![ViewWindowInstance { id: window_id.into(), window_kind_id: window_kind.into() }];
        let view = serde_json::to_string(&view).expect("preview view model json");
        for _ in 0..renders {
            self.render_preview(instance, body, &view, scope).await;
        }
    }

    async fn settled_document_text(&mut self, instance: u32) -> ArtifactTextFiles {
        for _ in 0..256 {
            self.poll(None);
            if let Ok(text) = plugin_document_text(&self.runtime, instance).await {
                return text;
            }
            std::thread::yield_now();
        }
        panic!("Procedural instance {instance} never answered its document text");
    }

    async fn render_preview(&mut self, instance: u32, body: &str, view: &str, scope: &mut OriginalFixtureScope) {
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            match plugin_render(&self.runtime, instance, body, view, scope.cx()).await {
                Ok(Some(())) => {
                    self.poll(None);
                    return;
                }
                Ok(None) => {
                    self.poll(None);
                    std::thread::yield_now();
                }
                Err(failure) => {
                    let diagnostic = format!("{failure:?}");
                    scope.retire_failure(failure);
                    panic!("Procedural preview render failed: {diagnostic}");
                }
            }
        }
        panic!("Procedural preview render did not complete");
    }

    pub fn retire_host(&mut self) {
        self.host.retire_host().expect("native Procedural fixture caller retires");
    }

    pub fn retire_instance(&mut self, lifetime: ActorInstanceLifetime, budget: usize) {
        let instance_id = lifetime.instance_id;
        let request = ActorInstanceCloseRequest { lifetime, request_sequence: 9 };
        let mut closed = self.send(Event::InstanceClose(request));
        for _ in 0..budget {
            if closed.lifecycle_receipt.is_some() {
                break;
            }
            closed = self.poll(None);
        }
        let accepted = closed.lifecycle_receipt.expect("close publishes Accepted");
        let ActorInstanceLifecycleReceipt::Accepted { close_generation, .. } = accepted else { panic!("close must publish Accepted first") };
        assert!(close_generation > 0);
        self.send(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: accepted }));
        for _ in 0..budget {
            if let Some(retired @ ActorInstanceLifecycleReceipt::Retired { close_generation: generation, .. }) = self.poll(None).lifecycle_receipt {
                assert_eq!(generation, close_generation);
                for _ in 0..8 {
                    self.send(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: retired }));
                    if self.runtime.guest_lifetimes.borrow().get(instance_id).is_none() {
                        return;
                    }
                }
                panic!("terminal ACK did not release instance {instance_id}");
            }
            std::thread::yield_now();
        }
        panic!("instance {instance_id} did not retire within {budget} turns");
    }
}
