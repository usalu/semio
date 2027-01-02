//! 📬️ Kernel client: the kernel future, the global client and its request methods.
use super::*;

//#region 🎠️KernelRuntime
//#region 🔖️KernelFuture — the leaf `Future` every `ProgramBridgeEntry` async method awaits
/// 🌉 The genuinely-yielding leaf every plugin call now awaits, replacing the old in-process
/// `WasmPluginRuntime::exchange` blocking call. The renderer worker-pool and app-task drivers
/// supply its `Waker`; this future only stores and wakes the most recent one.
pub struct KernelFuture {
    pub slot: Arc<ResponseSlot>,
    pub request: Option<KernelRequest>,
    pub queue: Arc<KernelRequestQueue>,
    pub finished: bool,
}

impl Drop for KernelFuture {
    fn drop(&mut self) {
        if !self.finished && self.request.is_none() {
            self.slot.abandoned.store(true, std::sync::atomic::Ordering::Release);
            self.queue.wake_consumer();
        }
    }
}

impl Future for KernelFuture {
    type Output = KernelOutcome;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if let Some(request) = this.request.take() {
            if let Err((request, slot)) = this.queue.try_push(request, this.slot.clone(), Some(cx.waker())) {
                drop(slot);
                this.request = Some(request);
                return Poll::Pending;
            }
        }
        let waker = cx.waker().clone();
        let mut state = this.slot.state.lock().expect("response slot lock");
        if let Some(outcome) = state.result.take() {
            let previous = state.waker.take();
            drop(state);
            drop(previous);
            this.finished = true;
            return Poll::Ready(outcome);
        }
        let previous = state.waker.replace(waker);
        drop(state);
        drop(previous);
        Poll::Pending
    }
}

/// 🪟️ Owns one validated SurfaceHidden request until its exchange completes.
#[must_use = "retain the hide exchange until it completes or return its unsubmitted surface"]
pub struct KernelSurfaceHide {
    exchange: KernelFuture,
}

impl KernelSurfaceHide {
    /// 📤️ Returns the original surface only while the request still belongs to the caller.
    pub fn return_unsubmitted(mut self) -> Result<String, Self> {
        let Some(request) = self.exchange.request.take() else { return Err(self); };
        self.exchange.finished = true;
        let KernelRequest::Exchange { event, .. } = request else { unreachable!("surface hide owns only an exchange") };
        let Event::SurfaceHidden { surface } = event.into_event() else { unreachable!("surface hide owns only a hidden event") };
        Ok(surface)
    }
}

impl Future for KernelSurfaceHide {
    type Output = Result<ExchangeOutcome, ProgramFault>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.get_mut().exchange).poll(cx).map(exchange_outcome)
    }
}

fn exchange_outcome(outcome: KernelOutcome) -> Result<ExchangeOutcome, ProgramFault> {
    match outcome {
        KernelOutcome::Exchanged(result) => result,
        KernelOutcome::Created(_) => Err("kernel: unexpected Created response for exchange".into()),
        KernelOutcome::ProductReplayMounted(_) => Err("kernel: unexpected product replay response for exchange".into()),
        KernelOutcome::Preflighted(_) => Err("kernel: unexpected preflight response".into()),
        KernelOutcome::QueryDeclined => Err("kernel: unexpected query refusal".into()),
    }
}

/// 🎟️ A completed single-command page admission, owned by its original caller.
pub struct MountedCommandAdmission { origin: semio_framework::kernel::MountedUiActionOrigin, instance: u32 }

impl MountedCommandAdmission {
    /// 🔎️ Borrows the exact retained-page origin and instance.
    pub fn identity(&self) -> (semio_framework::kernel::MountedUiActionOrigin, u32) { (self.origin, self.instance) }
}

fn mounted_command_sequence(commands: &[protocol::AppCommand]) -> Option<u64> {
    match commands { [protocol::AppCommand::Command { seq, .. }] if *seq != 0 => Some(*seq), _ => None }
}

fn persistent_command_completion_port_ready() -> bool {
    KERNEL_REQUEST_QUEUE_CAPACITY != 0 && semio_framework::kernel::COMMAND_MAXIMUM_PAGES != 0 && semio_framework::kernel::COMMAND_MAXIMUM_BYTES >= semio_framework::kernel::COMMAND_PAGE_MAXIMUM_BYTES
}
//#endregion

//#region 🔖️KernelClient
#[derive(Clone)]
pub struct KernelClient {
    pub queue: Arc<KernelRequestQueue>,
    _task: Arc<KernelPoolFuture>,
    close_submissions: Arc<KernelCloseSubmissionRegistry>,
}

fn global_client() -> &'static OnceLock<KernelClient> {
    static CLIENT: OnceLock<KernelClient> = OnceLock::new();
    &CLIENT
}

impl KernelClient {
    /// ▶️ Mounts the kernel request state machine on the process-wide worker pool exactly once.
    pub fn get() -> KernelClient {
        global_client()
            .get_or_init(|| {
                let queue = Arc::new(KernelRequestQueue::default());
                let task = KernelPoolFuture::spawn(crate::renderer_worker_pool(), semio_framework_async::Lane::Interactive, run_kernel_pool(queue.clone(),semio_framework_job::default_now_us));
                install_job_progress_acknowledge(|token| KernelClient::get().try_acknowledge_job_progress(token));
                KernelClient { queue, _task: task, close_submissions: Arc::new(KernelCloseSubmissionRegistry::new()) }
            })
            .clone()
    }

    /// 🧪️ A client whose requests the caller takes from `queue` and answers itself; no kernel runs.
    #[cfg(any(test, feature = "testkit"))]
    pub fn scripted(queue: Arc<KernelRequestQueue>) -> KernelClient {
        KernelClient { queue, _task: KernelPoolFuture::spawn(crate::renderer_worker_pool(), semio_framework_async::Lane::Interactive, async {}), close_submissions: Arc::new(KernelCloseSubmissionRegistry::new()) }
    }

    /// 📬️ What the background turns of `instance` published since the last take.
    pub fn take_background_publication(&self, instance: u32, checkout: &BackgroundCheckout) -> Option<BackgroundPublication> {
        take_background_publication(instance, checkout)
    }

    fn submit(&self, request: KernelRequest) -> KernelFuture {
        KernelFuture { slot: Arc::new(ResponseSlot::default()), request: Some(request), queue: self.queue.clone(), finished: false }
    }

    pub fn try_acknowledge_job_progress(&self, token: JobProgressPresentationToken) -> bool {
        self.queue.try_push(KernelRequest::AcknowledgeJobProgress { token }, Arc::new(ResponseSlot::default()), None).is_ok()
    }

    /// 🔍️ Checks a digest-pinned native component without creating an app.
    pub async fn preflight_component(&self, wasm_path: &std::path::Path, plugin_id: &str, digest: &str, expected_bytes: Option<u64>, generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>) -> Result<(), ProgramFault> {
        let component_sha256 = parse_component_sha256(digest).ok_or("kernel: malformed native component digest")?;
        if generation.as_ref().is_some_and(|lease| !lease.is_usable_for(plugin_id, wasm_path, &component_sha256)) { return Err("kernel: native generation authority unavailable".into()); }
        let owner = open_create_app_source(CreateAppBorrowed { path: wasm_path, plugin: plugin_id, app: "", schema: "" }).await.map_err(ProgramFault::from)?;
        match self.submit(KernelRequest::PreflightComponent { owner, component_sha256, expected_bytes, generation }).await {
            KernelOutcome::Preflighted(result) => result,
            _ => Err("kernel: unexpected response for component preflight".into()),
        }
    }

    /// 🐣️ Compiles `wasm_path` (once per content hash), activates `app_id` on it and opens its first
    /// instance. `artifact_schema` is the document schema the app edits, empty for an app that edits
    /// none: the mounted component becomes that kind's codec in this process
    /// ([`semio_os_kernel::os_store::codec_registry::register_component_document_codec`]).
    pub async fn create_app(&self, wasm_path: &std::path::Path, plugin_id: &str, app_id: &str, artifact_schema: &str, component_sha256: Option<&str>) -> Result<u32, ProgramFault> {
        self.create_app_with_purpose(wasm_path, plugin_id, app_id, artifact_schema, component_sha256,
            semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary).await
    }

    /// 🎟️ Carries one publication purpose through native instance admission.
    pub async fn create_app_with_purpose(
        &self, wasm_path: &std::path::Path, plugin_id: &str, app_id: &str, artifact_schema: &str,
        component_sha256: Option<&str>, purpose: semio_framework::kernel::ActorInstanceOpenPurpose,
    ) -> Result<u32, ProgramFault> {
        self.create_app_with_purpose_and_generation(wasm_path, plugin_id, app_id, artifact_schema, component_sha256, purpose, None).await
    }

    /// 🔒️ Carries an optional producer lease through the native activation boundary.
    pub async fn create_app_with_purpose_and_generation(
        &self, wasm_path: &std::path::Path, plugin_id: &str, app_id: &str, artifact_schema: &str,
        component_sha256: Option<&str>, purpose: semio_framework::kernel::ActorInstanceOpenPurpose,
        generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>,
    ) -> Result<u32, ProgramFault> {
        if !semio_renderer_wgpu_kernel_protocol::valid_instance_open_purpose(&purpose) {
            return Err("kernel: invalid instance open purpose".into());
        }
        let component_sha256 = component_sha256.map(|pin| parse_component_sha256(pin).ok_or("kernel: malformed native component digest")).transpose()?;
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(plugin_id, wasm_path, &digest))) { return Err("kernel: native generation authority unavailable".into()); }
        let owner=open_create_app_source(CreateAppBorrowed{path:wasm_path,plugin:plugin_id,app:app_id,schema:artifact_schema}).await.map_err(ProgramFault::from)?;
        match self.submit(KernelRequest::CreateApp { owner, purpose, component_sha256, generation, close_preparation: None }).await {
            KernelOutcome::Created(result) => result,
            KernelOutcome::Exchanged(_) => Err("kernel: unexpected Exchanged response for create_app".into()),
            KernelOutcome::ProductReplayMounted(_) => Err("kernel: unexpected product replay response for create_app".into()),
            KernelOutcome::Preflighted(_) => Err("kernel: unexpected preflight response".into()),
            KernelOutcome::QueryDeclined => Err("kernel: unexpected query refusal".into()),
        }
    }

    /// 🎟️ Creates a temporary actor with its exact close authority reserved before activation.
    pub async fn create_temporary_app_with_generation(
        &self, wasm_path: &std::path::Path, plugin_id: &str, app_id: &str, artifact_schema: &str,
        component_sha256: Option<&str>, generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>,
    ) -> Result<(u32, KernelPreparedClose), ProgramFault> {
        let component_sha256 = component_sha256.map(|pin| parse_component_sha256(pin).ok_or("kernel: malformed native component digest")).transpose()?;
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(plugin_id, wasm_path, &digest))) { return Err("kernel: native generation authority unavailable".into()); }
        let sequence = reserve_seq()?;
        let preparation = semio_renderer_wgpu_kernel_protocol::KernelClosePreparation::reserve(
            self.queue.clone(), crate::renderer_worker_pool(), self.close_submissions.clone(), sequence.generation(),
        ).map_err(ProgramFault::from)?;
        sequence.commit()?;
        let owner = open_create_app_source(CreateAppBorrowed { path: wasm_path, plugin: plugin_id, app: app_id, schema: artifact_schema }).await.map_err(ProgramFault::from)?;
        let future = self.submit(KernelRequest::CreateApp { owner, purpose: semio_framework::kernel::ActorInstanceOpenPurpose::Ordinary, component_sha256, generation, close_preparation: Some(preparation) });
        let slot = future.slot.clone();
        match future.await {
            KernelOutcome::Created(result) => {
                let instance = result?;
                let close = slot.state.lock().expect("response slot lock").prepared_close.take().ok_or("kernel: temporary close authority missing")?;
                Ok((instance, close))
            }
            _ => Err("kernel: unexpected temporary create response".into()),
        }
    }

    /// 🧩️ Activates a runtime-installed extension beside the live parent instance (`activation.parent_instance`) without re-creating the parent, answering the extension's own instance id: its surfaces are addressed to that instance, and [`Self::begin_destroy_app`] of it retires it.
    pub async fn activate_extension(&self, wasm_path: &std::path::Path, activation: semio_renderer_wgpu_kernel_protocol::ExtensionActivation) -> Result<u32, ProgramFault> {
        self.activate_extension_with_generation(wasm_path, activation, None, None).await
    }

    /// 🔒️ Activates an extension only while its exact leased generation remains live.
    pub async fn activate_extension_with_generation(&self, wasm_path: &std::path::Path, activation: semio_renderer_wgpu_kernel_protocol::ExtensionActivation, component_sha256: Option<&str>, generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>) -> Result<u32, ProgramFault> {
        let component_sha256 = component_sha256.map(|pin| parse_component_sha256(pin).ok_or("kernel: malformed native component digest")).transpose()?;
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(&activation.extension.extension_id, wasm_path, &digest))) { return Err("kernel: native generation authority unavailable".into()); }
        let owner = open_create_app_source(CreateAppBorrowed { path: wasm_path, plugin: &activation.extension.extension_id, app: "", schema: "" }).await.map_err(ProgramFault::from)?;
        match self.submit(KernelRequest::ActivateExtension { owner, activation, component_sha256, generation }).await {
            KernelOutcome::Created(result) => result,
            KernelOutcome::Exchanged(_) => Err("kernel: unexpected Exchanged response for activate_extension".into()),
            KernelOutcome::ProductReplayMounted(_) => Err("kernel: unexpected product replay response for activate_extension".into()),
            KernelOutcome::Preflighted(_) => Err("kernel: unexpected preflight response".into()),
            KernelOutcome::QueryDeclined => Err("kernel: unexpected query refusal".into()),
        }
    }

    fn allocate_destroy_app(&self, instance: u32) -> Result<KernelCloseHandle, String> {
        let reservation = reserve_seq()?;
        let owner = Arc::new(KernelCloseSubmission {
            instance,
            realm: false,
            generation: reservation.generation(),
            queue: self.queue.clone(),
            pool: crate::renderer_worker_pool(),
            registry: Arc::downgrade(&self.close_submissions),
            phase: std::sync::atomic::AtomicU8::new(KERNEL_CLOSE_UNADMITTED),
            retry_woken: std::sync::atomic::AtomicBool::new(false),
            reservation: std::sync::Mutex::new(None),
            completion_waker: std::sync::Mutex::new(None),
        });
        reservation.commit()?;
        Ok(KernelCloseHandle { owner })
    }

    /// 🎟️ Reserves an exact owned instance close without starting it; dropping the returned guard starts retirement.
    pub fn prepare_destroy_app(&self, instance: u32) -> Result<KernelPreparedClose, String> {
        let handle = self.allocate_destroy_app(instance)?;
        KernelPreparedClose::try_prepare(handle)
            .map_err(|handle| if handle.owner.terminal_status() == Some(KernelCloseStatus::Fault) { "kernel: close reservation failed".into() } else { "kernel: close reservation admission blocked".into() })
    }

    pub fn begin_destroy_app(&self, instance: u32) -> Result<KernelCloseHandle, String> {
        let handle = self.allocate_destroy_app(instance)?;
        let _ = handle.poll();
        Ok(handle)
    }

    pub fn begin_close_realm(&self) -> Result<KernelCloseHandle, String> {
        let reservation = reserve_seq()?;
        let owner = Arc::new(KernelCloseSubmission {
            instance: u32::MAX,
            realm: true,
            generation: reservation.generation(),
            queue: self.queue.clone(),
            pool: crate::renderer_worker_pool(),
            registry: Arc::downgrade(&self.close_submissions),
            phase: std::sync::atomic::AtomicU8::new(KERNEL_CLOSE_UNADMITTED),
            retry_woken: std::sync::atomic::AtomicBool::new(false),
            reservation: std::sync::Mutex::new(None),
            completion_waker: std::sync::Mutex::new(None),
        });
        reservation.commit()?;
        let handle = KernelCloseHandle { owner };
        let _ = handle.poll();
        Ok(handle)
    }

    pub fn destroy_app(&self, instance: u32) {
        let Ok(handle) = self.begin_destroy_app(instance) else { return };
        match handle.poll() {
            KernelCloseStatus::Pending | KernelCloseStatus::Complete => {}
            KernelCloseStatus::AdmissionBlocked | KernelCloseStatus::Fault => {
                panic!("kernel destroy close authority was not admitted; ProgramBridge must retain and poll begin_destroy_app")
            }
        }
    }

    pub async fn exchange_commands(&self, instance: u32, commands: Vec<protocol::AppCommand>) -> Result<ExchangeOutcome, ProgramFault> {
        self.exchange_commands_inner(instance, commands, false).await.map(|(outcome, _)| outcome)
    }

    /// 🎫️ Returns the exact admitted page origin for a single mounted command after successful ingress.
    pub async fn exchange_commands_with_origin(&self, instance: u32, commands: Vec<protocol::AppCommand>) -> Result<(ExchangeOutcome, Option<MountedCommandAdmission>), ProgramFault> {
        self.exchange_commands_inner(instance, commands, true).await
    }

    async fn exchange_commands_inner(&self, instance: u32, commands: Vec<protocol::AppCommand>, capture_origin: bool) -> Result<(ExchangeOutcome, Option<MountedCommandAdmission>), ProgramFault> {
        let mounted_sequence = capture_origin.then(|| mounted_command_sequence(&commands)).flatten();
        if !persistent_command_completion_port_ready() {
            return Err(("persistent command completion submit/poll/cancel authority is not admitted".to_string()).into());
        }
        let mut envelopes = semio_framework::kernel::CommandEnvelopeSet::try_new().map_err(|fault| fault.describe())?;
        for command in commands {
            let seq = match mounted_sequence { Some(seq) => seq, None => next_seq()? };
            let command = protocol::encode_app_command(&command).await.map_err(|fault| fault.describe())?;
            if let Err((fault, rejected)) = envelopes.try_push(semio_framework::kernel::CommandEnvelope { instance, seq, command }) {
                self.queue.enqueue_retained(KernelRequest::CloseRejectedCommandBuild { key: u64::from(instance), owner: semio_framework::kernel::RejectedCommandBuild::new(envelopes, rejected) }, Arc::new(ResponseSlot::default())).await;
                return Err((fault.describe()).into());
            }
        }
        let reservation = reserve_seq()?;
        let generation = reservation.generation();
        let batch = match semio_framework::kernel::CommandBatch::try_new(generation, envelopes) {
            Ok(batch) => {
                reservation.commit()?;
                batch
            }
            Err((fault, owners)) => {
                self.queue.enqueue_retained(KernelRequest::CloseRejectedCommandBuild { key: u64::from(instance), owner: semio_framework::kernel::RejectedCommandBuild::from_admitted(owners) }, Arc::new(ResponseSlot::default())).await;
                return Err((fault.describe()).into());
            }
        };
        let driver = semio_framework::kernel::CommandBatchDriver::new(generation, batch);
        match self.submit(KernelRequest::ExchangeCommands { instance, driver }).await {
            KernelOutcome::Exchanged(result) => result.map(|outcome| (outcome, mounted_sequence.map(|action_sequence| MountedCommandAdmission { origin: semio_framework::kernel::MountedUiActionOrigin { activation_generation: generation, action_sequence }, instance }))),
            KernelOutcome::Created(_) => Err("kernel: unexpected Created response for command exchange".into()),
            KernelOutcome::ProductReplayMounted(_) => Err("kernel: unexpected product replay response for command exchange".into()),
            KernelOutcome::Preflighted(_) => Err("kernel: unexpected preflight response".into()),
            KernelOutcome::QueryDeclined => Err("kernel: unexpected query refusal".into()),
        }
    }

    /// 🛑️ Prepares exactly one instance-qualified surface hide without a transient event batch.
    pub fn begin_surface_hide(&self, instance: u32, surface: String) -> Result<KernelSurfaceHide, String> {
        let event = QueuedKernelEvent::try_from_hidden_surface(instance, surface)?;
        Ok(KernelSurfaceHide { exchange: self.submit(KernelRequest::Exchange { instance, event }) })
    }

    pub async fn exchange_events(&self, instance: u32, events: Vec<Event>) -> Result<ExchangeOutcome, ProgramFault> {
        let event = match QueuedKernelEvent::try_from_events_for_instance(instance, events) {
            Ok(event) => event,
            Err(owner) => {
                self.queue.enqueue_retained(KernelRequest::CloseRejectedEvents { owner }, Arc::new(ResponseSlot::default())).await;
                return Err(("only one bounded SurfaceVisible, document-backbone Message, shell Request or Completed event is admitted per kernel request turn".to_string()).into());
            }
        };
        exchange_outcome(self.submit(KernelRequest::Exchange { instance, event }).await)
    }

    /// 📨 Submits one bounded current-byte query into ordered pool publication custody.
    pub async fn exchange_current_byte_query_published(&self, instance: u32, event: Event) -> Result<Option<ExchangeOutcome>, ProgramFault> {
        let admitted = matches!(&event, Event::Request { from: MessageEndpoint::Shell { instance: origin }, capability, payload, .. } if origin.0 == instance.to_string() && capability == "current-byte-reference-v1" && payload.len() <= 87 && (payload.as_slice() == b"identity" || payload.starts_with(b"semio-blob:")));
        if !admitted {
            self.queue.enqueue_retained(KernelRequest::CloseRejectedEvents { owner: RejectedKernelEvents { events: std::collections::VecDeque::from([event]) } }, Arc::new(ResponseSlot::default())).await;
            return Ok(None);
        }
        let event = match QueuedKernelEvent::try_from_events(vec![event]) {
            Ok(event) => event,
            Err(owner) => {
                self.queue.enqueue_retained(KernelRequest::CloseRejectedEvents { owner }, Arc::new(ResponseSlot::default())).await;
                return Ok(None);
            }
        };
        match self.submit(KernelRequest::ExchangePublished { instance, event }).await {
            KernelOutcome::Exchanged(result) => result.map(Some),
            KernelOutcome::QueryDeclined => Ok(None),
            _ => Err("kernel: unexpected response for current-byte query exchange".into()),
        }
    }

    /// ⏱️ Waits between polls without checking out a guest actor or blocking a renderer thread.
    pub async fn wait_for_export_poll(&self, milliseconds: u64) {
        let pool = crate::renderer_worker_pool();
        pool.timer().sleep_until(pool.now_ms().saturating_add(milliseconds)).await;
    }

    /// 📬 Takes an admitted full-outcome lease; later publications remain blocked until commit.
    pub fn take_current_byte_query_publication(&self, instance: u32) -> Option<PublicationLease<BackgroundPublication, Result<ExchangeOutcome, ProgramFault>>> {
        take_query_publication(instance)
    }

    /// 🎞️ Submits one authorized original-media control, fixed page or continuation.
    pub async fn exchange_original_media(&self, instance: u32, event: Event) -> Result<ExchangeOutcome, ProgramFault> {
        let event = match QueuedKernelEvent::try_from_original_media(instance, event) {
            Ok(event) => event,
            Err(owner) => {
                self.queue.enqueue_retained(KernelRequest::CloseRejectedEvents { owner }, Arc::new(ResponseSlot::default())).await;
                return Err("kernel: invalid original-media crossing".into());
            }
        };
        match self.submit(KernelRequest::Exchange { instance, event }).await {
            KernelOutcome::Exchanged(result) => result,
            _ => Err("kernel: unexpected response for original-media exchange".into()),
        }
    }

    pub async fn advance_retained(&self, instance: u32, surface: SurfaceId) -> Result<ExchangeOutcome, ProgramFault> {
        match self.submit(KernelRequest::AdvanceRetained { instance, surface }).await {
            KernelOutcome::Exchanged(result) => result,
            KernelOutcome::Created(_) => Err("kernel: unexpected Created response for retained advance".into()),
            KernelOutcome::ProductReplayMounted(_) => Err("kernel: unexpected product replay response for retained advance".into()),
            KernelOutcome::Preflighted(_) => Err("kernel: unexpected preflight response".into()),
            KernelOutcome::QueryDeclined => Err("kernel: unexpected query refusal".into()),
        }
    }

    pub async fn mount_product_replay(&self, owner: MountedProductReplayRequest) -> Result<(), MountedProductReplayRequest> {
        match self.submit(KernelRequest::MountProductReplay { owner }).await {
            KernelOutcome::ProductReplayMounted(result) => result,
            KernelOutcome::Created(_) | KernelOutcome::Preflighted(_) | KernelOutcome::Exchanged(_) | KernelOutcome::QueryDeclined => unreachable!("mounted product replay request has one response class"),
        }
    }

    pub fn reserve_product_replay_admission(&self, instance: u32) -> Result<MountedProductReplayAdmissionPermit, String> {
        let token = mounted_product_replay_refusal_registry().lock().expect("product replay refusal lock").reserve(instance).ok_or_else(|| "mounted product replay refusal capacity is full before exchange".to_string())?;
        Ok(MountedProductReplayAdmissionPermit { token: Some(token) })
    }

    pub async fn retire_product_replay(&self, owner: MountedProductReplayRequest) {
        match self.submit(KernelRequest::RetireProductReplay { owner }).await {
            KernelOutcome::ProductReplayMounted(Ok(())) => {}
            KernelOutcome::ProductReplayMounted(Err(owner)) => owner.retire(),
            KernelOutcome::Created(_) | KernelOutcome::Preflighted(_) | KernelOutcome::Exchanged(_) | KernelOutcome::QueryDeclined => unreachable!("product replay retirement has one response class"),
        }
    }

    pub async fn retire_product_replay_refusal(&self, owner: RefusedProductReplay) {
        match self.submit(KernelRequest::RetireProductReplayRefusal { owner }).await {
            KernelOutcome::ProductReplayMounted(Ok(())) => {}
            KernelOutcome::ProductReplayMounted(Err(_)) => unreachable!("typed product refusal has no raw request response"),
            KernelOutcome::Created(_) | KernelOutcome::Preflighted(_) | KernelOutcome::Exchanged(_) | KernelOutcome::QueryDeclined => unreachable!("product replay refusal retirement has one response class"),
        }
    }

    pub async fn advance_product_replay(&self, instance: u32) -> Result<(), ProgramFault> {
        match self.submit(KernelRequest::AdvanceProductReplay { instance }).await {
            KernelOutcome::Exchanged(result) => result.map(|_| ()),
            KernelOutcome::Created(_) => Err("kernel: unexpected Created response for product replay advance".into()),
            KernelOutcome::ProductReplayMounted(_) => Err("kernel: unexpected mount response for product replay advance".into()),
            KernelOutcome::Preflighted(_) => Err("kernel: unexpected preflight response".into()),
            KernelOutcome::QueryDeclined => Err("kernel: unexpected query refusal".into()),
        }
    }
}
//#endregion
//#endregion 🎠️KernelRuntime

fn parse_component_sha256(pin: &str) -> Option<[u8; 32]> {
    if pin.len() != 64 || !pin.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f')) {
        return None;
    }
    let mut digest = [0; 32];
    for (byte, pair) in digest.iter_mut().zip(pin.as_bytes().chunks_exact(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(digest)
}

#[cfg(test)]
mod component_pin_tests {
    #[test]
    fn component_pin_matches_only_the_admitted_generation() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️component-pin.json")).unwrap();
        for case in cases {
            let bytes = case["bytes"].as_str().unwrap().as_bytes();
            let pin = super::parse_component_sha256(case["sha256"].as_str().unwrap());
            assert_eq!(pin.is_some_and(|expected| semio_framework_hash::Sha256::digest(bytes) == expected), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        }
    }
}

#[cfg(test)]
mod mounted_command_origin_tests {
    use super::*;
    #[test]
    fn only_a_single_nonzero_command_receives_its_own_page_sequence() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️mounted-command-origin.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let seq = row["sequence"].as_u64().unwrap();
            let command = || if row["command"].as_bool().unwrap() { protocol::AppCommand::Command { seq, command: Vec::new(), view_state: Vec::new() } } else { protocol::AppCommand::ReadDocument { seq } };
            let commands = (0..row["count"].as_u64().unwrap()).map(|_| command()).collect::<Vec<_>>();
            assert_eq!(mounted_command_sequence(&commands), row["expected"].as_u64(), "{}", row["name"]);
        }
    }
}

#[cfg(test)]
mod staged_hidden_ingress_tests {
    use super::*;
    struct Noop;
    impl std::task::Wake for Noop { fn wake(self: Arc<Self>) {} }
    #[test]
    fn typed_surface_hide_returns_the_exact_unsubmitted_surfaces() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("staged-hidden-ingress.json")).unwrap();
        let queue = Arc::new(KernelRequestQueue::default());
        let client = KernelClient::scripted(queue.clone());
        for row in rows {
            let surface = row["surface"].as_str().unwrap().to_owned();
            let pointer = surface.as_ptr();
            let started = client.begin_surface_hide(row["instance"].as_u64().unwrap() as u32, surface);
            assert_eq!(started.is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
            let returned = match started {
                Ok(hide) => hide.return_unsubmitted().ok().expect("unsubmitted hide returns original surface"),
                Err(surface) => surface,
            };
            assert_eq!(returned.as_ptr(), pointer);
            assert_eq!(returned, row["surface"].as_str().unwrap());
        }
        assert!(queue.try_next().is_none());
    }

    #[test]
    fn a_submitted_surface_hide_keeps_the_same_pending_response_without_requeueing() {
        let queue = Arc::new(KernelRequestQueue::default());
        let client = KernelClient::scripted(queue.clone());
        let mut hide = client.begin_surface_hide(17, "17:inspector".to_owned()).expect("scoped hide");
        let waker = std::task::Waker::from(Arc::new(Noop));
        let mut cx = std::task::Context::from_waker(&waker);
        assert!(Pin::new(&mut hide).poll(&mut cx).is_pending());
        let (request, slot) = queue.try_next().expect("one submitted hide");
        let KernelRequest::Exchange { instance: 17, event } = request else { panic!("unexpected hide request") };
        assert!(matches!(event.into_event(), Event::SurfaceHidden { surface } if surface == "17:inspector"));
        let mut hide = hide.return_unsubmitted().err().expect("queue already owns the surface");
        assert!(Pin::new(&mut hide).poll(&mut cx).is_pending());
        assert!(queue.try_next().is_none());
        slot.state.lock().expect("response slot").result = Some(KernelOutcome::Exchanged(Err("staging.fixture-result".into())));
        assert!(matches!(Pin::new(&mut hide).poll(&mut cx), Poll::Ready(Err(fault)) if fault.to_string().contains("staging.fixture-result")));
    }

    #[test]
    fn exchange_events_enqueues_only_exact_instance_surface_hide() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("staged-hidden-ingress.json")).unwrap();
        for row in rows {
            let instance = row["instance"].as_u64().unwrap() as u32;
            let surface = row["surface"].as_str().unwrap();
            let queue = Arc::new(KernelRequestQueue::default());
            let client = KernelClient::scripted(queue.clone());
            let mut future = Box::pin(client.exchange_events(instance, vec![Event::SurfaceHidden { surface: surface.to_owned() }]));
            let waker = std::task::Waker::from(Arc::new(Noop));
            let mut cx = std::task::Context::from_waker(&waker);
            let _ = future.as_mut().poll(&mut cx);
            let (request, _slot) = queue.try_next().expect("queued admitted or rejected owner");
            match (row["accepted"].as_bool().unwrap(), request) {
                (true, KernelRequest::Exchange { instance: actual, event }) => {
                    assert_eq!(actual, instance);
                    match event.into_event() { Event::SurfaceHidden { surface: actual } => assert_eq!(actual, surface), _ => panic!("wrong event") }
                }
                (false, KernelRequest::CloseRejectedEvents { .. }) => {}
                _ => panic!("incorrect hide admission: {}", row["id"]),
            }
        }
    }
}
