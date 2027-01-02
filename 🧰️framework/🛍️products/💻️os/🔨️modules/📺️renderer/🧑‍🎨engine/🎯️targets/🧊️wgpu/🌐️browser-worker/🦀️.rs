//! 🧵️ Dedicated browser Worker owner for the complete frame transaction and OffscreenCanvas surface.

use semio_renderer_wgpu_shell_frame_pumps::ActionsBoot;
use semio_renderer_wgpu_program_bridge::{filter_plugins, parse_plugin_entries, ProgramBridgeEntry};
use semio_renderer_wgpu_shell_state::ShellState;
use semio_renderer_wgpu_frame_actions::AppInteractionState;
use semio_renderer_wgpu_frame_presentation::AppPresenter;
use semio_renderer_wgpu_app_runtime::AppRuntime;
use semio_renderer_wgpu_asset_authority::RendererAssetFetchOwner;
use semio_renderer_wgpu_runtime_mailbox::{RendererAssetDecodeTurnKind, RuntimeMailbox};
use infinite_world::world::{WorldAssetRequestKind, WorldAssetResponsePage, WORLD_ASSET_RESPONSE_BYTE_CAPACITY, WORLD_ASSET_RESPONSE_PAGE_BYTES};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::rc::Rc;
use ui_host::{WindowDelegate, WindowMetrics};
use ui_render::{DispatchEvent, EventModifiers, ImeEvent, InvalidationReason, PhysicalSize, PointerButton, PointerId, PointerInfo, PointerKind};
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_draw_contract::{DrawList, IconAtlas};
use semio_ui_text::FontAtlas;
use semio_ui_wgpu_input::{InputState, PointerModifiers};
use semio_ui_prepared::OffscreenPresentToken;
use semio_ui_theme::Theme;
use ui_gpu::{GpuContext};
use wasm_bindgen::prelude::*;
use semio_plugin::reactor::original_actor_context::{OriginalActorFixedCall, OriginalEscrowExtent};

const MESSAGE_BYTE_CAPACITY: usize = 4 * 1024;
const TEXT_STREAM_CAPACITY: usize = 64;
const TEXT_BYTE_CAPACITY: usize = 256 * 1024;
const ICON_SOURCE_CAPACITY: usize = 512;
const HUB_STATUS_EVENT_CAPACITY: usize = 64;

//#region 📥️Wire
/// 📥️ The wire vocabulary itself lives in `../🎮️input-wire/🦀️.rs` — platform-neutral declarations
/// plus their stateless projection onto `DispatchEvent`, mounted natively so one language-neutral
/// fixture can be answered by an ordinary `cargo test`. What stays HERE is everything that needs the
/// Worker: its byte/item credits, its segmented text streams, and the `#[wasm_bindgen]` host.
use semio_renderer_wgpu_host_plumbing::input_wire::{accessibility_address_within_credits, pointer, stateless_dispatch, BrowserBatch, BrowserPointerKind, BrowserWireEvent, TextTarget};

struct PendingText {
    stream_id: u64,
    target: TextTarget,
    declared_bytes: usize,
    bytes: usize,
}

enum PendingHubDocumentEvent {
    Status(String, semio_renderer_wgpu_contracts::ShellHubRemoteV1),
    Close(String),
}

impl PendingHubDocumentEvent {
    fn document_key(&self) -> &str {
        match self {
            Self::Status(document_key, _) | Self::Close(document_key) => document_key,
        }
    }
}

use semio_renderer_wgpu_host_plumbing::browser_original_output::{BrowserTickOutput, BrowserMediaOutput, OriginalBrowserOutput};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowserBootStepOutput {
    stage: &'static str,
    progress: f32,
    shell_boot: bool,
    complete: bool,
    /// ⏱️ What this ONE bootstrap phase executed for, in microseconds, measured inside the Worker
    /// isolate. The JS driver prices its own `renderer-bootstrap` turn against the browser-owned
    /// suspension ledger, which cannot separate this phase's work from the Worker being descheduled;
    /// this reading can, because it never leaves the phase. Reported, never a verdict — the phase
    /// machine below is already the chunking, one phase per macrotask.
    elapsed_us: u32,
}

/// 🧱️ One bootstrap phase's own answer, before the driver stamps what it cost. Split from
/// [`BrowserBootStepOutput`] so the phase machine's arms stay declarations of WHAT the phase is and
/// the measurement is taken in exactly one place.
struct BootPhase {
    stage: &'static str,
    progress: f32,
    shell_boot: bool,
    complete: bool,
}

/// ⏱️ `performance.now()` inside the frame Worker — the only sub-millisecond monotonic clock a Worker
/// isolate publishes (`js_sys::Date::now()` is wall time at millisecond resolution, too coarse to price
/// a boot phase). Falls back to `0.0`, which the caller reads as a zero-length span, when the isolate
/// exposes no performance object at all.
fn worker_now_ms() -> f64 {
    use wasm_bindgen::JsCast;
    js_sys::global().dyn_into::<web_sys::WorkerGlobalScope>().ok().and_then(|scope| scope.performance()).map(|performance| performance.now()).unwrap_or(0.0)
}

//#endregion 📥️Wire

//#region 🧵️Runtime
#[wasm_bindgen]
pub struct BrowserRendererWorker {
    host: Option<semio_renderer_wgpu_host_winit::os_host::OsHost>,
    original_frame:Option<Box<semio_plugin::reactor::original_actor_context::OriginalActorGuestEntry>>,
    original_receipt:semio_plugin::reactor::original_actor_context::OriginalActorFixedReceipt,
    original_output:Option<OriginalBrowserOutput>,
    output_input_turn:bool,
    original_failure_output:Option<semio_framework_job::JobOutcomeDescriptor>,
    retired_host: Option<semio_renderer_wgpu_host_winit::os_host::OsHostRetirement>,
    text_streams: [Option<PendingText>; TEXT_STREAM_CAPACITY],
    text_bytes: usize,
    latest_generation: u64,
    quarantined: Option<String>,
    close_phase: u8,
    asset_fetch: Option<RendererAssetFetchOwner>,
    asset_blocked: Option<RendererAssetFetchOwner>,
    asset_blocked_page: Option<WorldAssetResponsePage>,
    hub_status_events: VecDeque<PendingHubDocumentEvent>,
}


struct BrowserFrameClose<'a>{
    host:&'a mut Option<semio_renderer_wgpu_host_winit::os_host::OsHost>,
    original_output:&'a mut Option<OriginalBrowserOutput>,
    original_failure_output:&'a mut Option<semio_framework_job::JobOutcomeDescriptor>,
    retired_host:&'a mut Option<semio_renderer_wgpu_host_winit::os_host::OsHostRetirement>,
    text_streams:&'a mut [Option<PendingText>;TEXT_STREAM_CAPACITY],
    text_bytes:&'a mut usize,
    close_phase:&'a mut u8,
    asset_fetch:&'a mut Option<RendererAssetFetchOwner>,
    asset_blocked:&'a mut Option<RendererAssetFetchOwner>,
    asset_blocked_page:&'a mut Option<WorldAssetResponsePage>,
}
impl BrowserFrameClose<'_>{
    fn close_step_on_original(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(false)}
        if self.original_failure_output.is_some(){return acknowledge_original_failure(self.original_failure_output,cx).map(|_|false)}
        if let Some(output)=self.original_output.as_mut(){if !output.close_step(cx)?{return Ok(false)}if cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_depth==0{return Ok(false)}cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);*self.original_output=None;return Ok(false)}
        if self.asset_blocked_page.take().is_some() {
            return Ok(false);
        }
        if let Some(mut owner) = self.asset_fetch.take() {
            owner.begin_close();
            let Some(host) = self.host.as_ref() else {
                *self.asset_blocked = Some(owner);
                return Ok(false);
            };
            if let Err(owner) = host.runtime.return_renderer_asset_owner(owner) {
                *self.asset_blocked = Some(owner);
            }
            return Ok(false);
        }
        if let Some(owner) = self.asset_blocked.as_mut() {
            if !owner.close_step() {
                return Ok(false);
            }
            *self.asset_blocked = None;
            return Ok(false);
        }
        if *self.close_phase == 0 {
            let Some(host) = self.host.as_mut() else { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"renderer host disappeared before shared asset retirement").into()) };
            if !host.close_asset_decode_step(cx)? || !host.runtime.close_renderer_asset_step(cx)? {
                return Ok(false);
            }
            *self.close_phase = 1;
            return Ok(false);
        }
        if *self.close_phase == 1 {
            let Some(host) = self.host.as_mut() else { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"renderer host disappeared before frame cancellation").into()) };
            if !host.frame_build.close_original_frame_step(cx)? || !host.frame_build.terminal_is_empty() {
                return Ok(false);
            }
            *self.close_phase = 2;
            return Ok(false);
        }
        if *self.close_phase == 2 {
            if let Some(slot) = self.text_streams.iter().position(Option::is_some) {
                let stream_id = self.text_streams[slot].as_ref().expect("text stream slot").stream_id;
                if let Some(stream)=self.text_streams[slot].take(){*self.text_bytes=self.text_bytes.saturating_sub(stream.bytes);if matches!(stream.target,TextTarget::Text|TextTarget::Paste|TextTarget::PasteImageDataUrl){let host=self.host.as_mut().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original text cleanup lost its host"))?;host.handle_event(DispatchEvent::TextEditAbort{stream:stream_id});}}
                return Ok(false);
            }
            *self.close_phase = 3;
            return Ok(false);
        }
        if *self.close_phase == 3 {
            let Some(host) = self.host.as_mut() else { return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"renderer host disappeared before event retirement").into()) };
            if !host.events.close_step() || !host.events.terminal_is_empty() {
                return Ok(false);
            }
            *self.close_phase = 4;
            return Ok(false);
        }
        if *self.close_phase == 4 {
            let Some(host)=self.host.as_ref()else{return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original snapshot close lost its host").into())};
            if !host.snapshot_sink.close_on_original_caller(cx)?{return Ok(false)}
            *self.close_phase = 5;
            return Ok(false);
        }
        if *self.close_phase == 5 {
            if self.host.is_some() {
                let Some(retirement) = semio_renderer_wgpu_host_winit::os_host::OsHost::try_into_retirement(self.host, cx)? else {
                    return Ok(false);
                };
                *self.retired_host = Some(retirement);
            }
            *self.close_phase = 6;
            return Ok(false);
        }
        if let Some(retired) = self.retired_host.as_mut() {
            if !retired.close_step(cx)? {
                return Ok(false);
            }
            if !retired.terminal_is_empty() {
                return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"renderer host retirement completed without a terminal-empty witness").into());
            }
            *self.retired_host = None;
            return Ok(false);
        }
        Ok(true)
    }

}

#[wasm_bindgen]
extern "C"{#[wasm_bindgen(catch,js_name=semioOriginalFrameClockUs)]fn original_frame_clock()->Result<u64,JsValue>;}
fn original_frame_now_us()->Option<u64>{original_frame_clock().ok()}
thread_local!{static ORIGINAL_FRAME_CLOCK_BINDING:std::cell::Cell<u64>=const{std::cell::Cell::new(0)};}
const FRAME_SCALAR_RECEIPT_ESCROW: OriginalEscrowExtent = OriginalEscrowExtent { pointer: 0, length: 0 };

/// 🏟️ One funded admission turn of the frame entry, shared by the bootstrap that registers the UI arena before any shell value exists and the finished Worker that continues the same entry.
fn admit_original_frame_turn(entry:&mut semio_plugin::reactor::original_actor_context::OriginalActorGuestEntry,receipt:&mut semio_plugin::reactor::original_actor_context::OriginalActorFixedReceipt,input:semio_framework_actor::RetainedTurnInput,fuel:u64,deadline_us:u64)->bool{
    let original=entry.admit_frame_step(input,semio_framework_job::StepBudget::new(fuel,deadline_us,input.grant),original_frame_now_us);
    let reply=semio_framework_actor::retained_context::OriginalActorAdmissionReply::borrow_original(&original);receipt.write_admission(&reply, FRAME_SCALAR_RECEIPT_ESCROW).expect("same-worker original admission scalar receipt");reply.ready
}

/// 🌱️ Publishes the actual prepaid bootstrap or guarded Source admission loan.
fn admit_original_frame_owned_turn(entry:&mut semio_plugin::reactor::original_actor_context::OriginalActorGuestEntry,input:semio_framework_actor::RetainedTurnInput,fuel:u64,deadline_us:u64)->Result<u64,JsValue>{
    let budget=semio_framework_actor::OriginalJobBudget{input,retained_policy:input.grant,fuel,deadline_us,cancelled:false};
    let result=entry.admit_owned_header_step(budget,original_frame_now_us,||ORIGINAL_FRAME_CLOCK_BINDING.with(|clock|clock.get()),|binding|ORIGINAL_FRAME_CLOCK_BINDING.with(|clock|clock.set(binding)),|_|Ok(())).map_err(|error|js_error("original-frame-admission",&error.to_string()))?;
    match result{Some(word)if word>>32==304=>Ok(word),Some(_)=>entry.expose_source_header().map_err(|error|js_error("original-frame-admission",&error.to_string())),None=>Err(js_error("original-frame-admission","guarded admission has no complete loan"))}
}

/// 🔁️ Returns the actual predecessor receipt for one direct frame succession attempt.
fn succeed_original_frame_turn(entry:&mut semio_plugin::reactor::original_actor_context::OriginalActorGuestEntry,receipt:&mut semio_plugin::reactor::original_actor_context::OriginalActorFixedReceipt,input:semio_framework_actor::RetainedTurnInput,successor:u64,grant:semio_framework_value::RetainedCloneGrant,fuel:u64)->u8{
    let succession=semio_framework_actor::OriginalActorSuccession{operation:input.operation,generation:input.generation,epoch:input.epoch,successor,grant,fuel};
    let budget=semio_framework_actor::OriginalJobBudget{input,retained_policy:input.grant,fuel:input.work.fuel,deadline_us:input.work.absolute_deadline_us,cancelled:false};
    let original=entry.succeed_step(budget,original_frame_now_us,succession);
    let reply=semio_framework_actor::retained_context::OriginalActorAdmissionReply::borrow_original(&original);
    receipt.write_admission(&reply,FRAME_SCALAR_RECEIPT_ESCROW).expect("same-worker original succession scalar receipt");
    if reply.ready{1}else if reply.refusal==Some(semio_framework_value::ValueRefusalKind::OwnershipLimit){2}else if reply.refusal.is_none(){0}else{3}
}

/// 🧾️ Scalar ordinal `index` of the inline native admission tuple.
fn original_receipt_scalar(receipt:&semio_plugin::reactor::original_actor_context::OriginalActorFixedReceipt,index:usize)->Result<u64,JsValue>{let bytes=receipt.bytes();if index>=16{return Err(js_error("original-frame-receipt","original scalar ordinal is absent"))}Ok(u64::from_le_bytes(bytes[8+index*8..16+index*8].try_into().unwrap()))}

fn original_frame_input(operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64)->semio_framework_actor::RetainedTurnInput {
    semio_framework_actor::RetainedTurnInput {
        operation, generation, epoch,
        work: semio_framework_actor::OriginalActorTurnWork { clock_binding: operation, absolute_deadline_us: deadline_us, fuel },
        grant: semio_framework_value::RetainedCloneGrant { maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth },
    }
}

fn acknowledge_original_failure(output:&mut Option<semio_framework_job::JobOutcomeDescriptor>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
    if cx.should_yield(){return Ok(false)}let Some(descriptor)=output.as_mut()else{return Ok(true)};let turn=descriptor.acknowledge(cx.retained_grant());semio_framework_job::receive_original_retained_work(cx,turn)?;if !descriptor.is_acknowledged(){return Ok(false)}drop(output.take());Ok(true)
}

#[wasm_bindgen]
impl BrowserRendererWorker {
    /// 🔁️ Offers the authenticated successor to the live frame entry.
    #[wasm_bindgen(js_name=succeedOriginalFrame)]
    pub fn succeed_original_frame(&mut self,operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64,successor:u64,next_items:usize,next_copy:usize,next_capacity:usize,next_release:usize,next_depth:usize,next_fuel:u64)->u8{
        let input=original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);
        let grant=semio_framework_value::RetainedCloneGrant{maximum_items:next_items,maximum_copy_bytes:next_copy,maximum_capacity_bytes:next_capacity,maximum_release_bytes:next_release,maximum_depth:next_depth};
        succeed_original_frame_turn(self.original_frame.as_mut().expect("original frame entry available"),&mut self.original_receipt,input,successor,grant,next_fuel)
    }
    /// 🌱️ The initiating frame stock pays each native authority birth before a producer runs.
    #[wasm_bindgen(js_name=admitOriginalFrame)]
    pub fn admit_original_frame(&mut self,operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64)->bool{
        let input=original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);
        admit_original_frame_turn(self.original_frame.as_mut().expect("original frame entry available"),&mut self.original_receipt,input,fuel,deadline_us)
    }
    /// 📤️ Lends the native guarded admission frame without copying its custody.
    #[wasm_bindgen(js_name=admitOriginalFrameOwned)]
    pub fn admit_original_frame_owned(&mut self,operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64)->Result<u64,JsValue>{let input=original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);admit_original_frame_owned_turn(self.original_frame.as_mut().ok_or_else(||js_error("original-frame-admission","original frame entry absent"))?,input,fuel,deadline_us)}
    /// 🧾️ Scalar reads borrow the same inline native tuple without an output allocation.
    #[wasm_bindgen(js_name=originalFrameReceiptScalar)]
    pub fn original_frame_receipt_scalar(&self,index:usize)->Result<u64,JsValue>{original_receipt_scalar(&self.original_receipt,index)}
    #[wasm_bindgen(js_name=originalFrameReceiptRefusal)]
    pub fn original_frame_receipt_refusal(&self)->u8{self.original_receipt.bytes()[6]}
    /// 📤️ Exposes only the prepared and guarded original Source header loan.
    #[wasm_bindgen(js_name=exposeOriginalFrameHeader)]
    pub fn expose_original_frame_header(&mut self)->Result<u64,JsValue>{self.original_frame.as_mut().ok_or_else(||js_error("original-frame-header","original frame entry absent"))?.expose_source_header().map_err(|error|js_error("original-frame-header",&error.to_string()))}
    /// 📥️ Returns the exact physical loan; paid Source acceptance remains a later turn.
    #[wasm_bindgen(js_name=releaseOriginalFrameHeader)]
    pub fn release_original_frame_header(&mut self,pointer:u32,length:u32)->Result<bool,JsValue>{let entry=self.original_frame.as_mut().ok_or_else(||js_error("original-frame-header","original frame entry absent"))?;let source=entry.release_source_header(pointer as usize,length as usize).map_err(|error|js_error("original-frame-header",&error.to_string()))?;if source{return Ok(true)}entry.release_bootstrap_header(pointer as usize,length as usize).map_err(|error|js_error("original-frame-header",&error.to_string()))}
    /// 📦️ Scalar wire reads expose the retained original buffer without a wasm-bindgen Vec copy.
    #[wasm_bindgen(js_name=originalFrameOutputLength)]
    pub fn original_frame_output_length(&self)->usize{if let Some(descriptor)=self.original_failure_output.as_ref(){return self.original_frame.as_ref().and_then(|entry|entry.borrow_failure_outcome(descriptor).ok()).and_then(|view|match view{semio_framework_job::JobOutcomeView::Fault{detail,..}=>Some(detail.len()),_=>None}).unwrap_or(0)}self.original_output.as_ref().and_then(OriginalBrowserOutput::bytes).map_or(0,|bytes|bytes.len())}
    #[wasm_bindgen(js_name=originalFrameOutputByte)]
    pub fn original_frame_output_byte(&self,index:usize)->Result<u8,JsValue>{if let Some(descriptor)=self.original_failure_output.as_ref(){return self.original_frame.as_ref().and_then(|entry|entry.borrow_failure_outcome(descriptor).ok()).and_then(|view|match view{semio_framework_job::JobOutcomeView::Fault{detail,..}=>detail.original_byte_at(index),_=>None}).ok_or_else(||js_error("original-frame-failure-output","original Pack failure ordinal is absent"))}self.original_output.as_ref().and_then(OriginalBrowserOutput::bytes).and_then(|bytes|bytes.get(index)).copied().ok_or_else(||js_error("original-frame-output","original output ordinal is absent"))}
    #[wasm_bindgen(js_name=acknowledgeOriginalFrameOutput)]
    pub fn acknowledge_original_frame_output(&mut self,operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64)->bool{
        let input=original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);let mut recipient=Default::default();
        let original=self.original_frame.as_mut().expect("original frame entry available").dispatch_cleanup_step(input,semio_framework_job::StepBudget::new(fuel,deadline_us,input.grant),&mut recipient,original_frame_now_us,|cx|{if self.original_failure_output.is_some(){return acknowledge_original_failure(&mut self.original_failure_output,cx)}let Some(output)=self.original_output.as_mut()else{return Ok(true)};if !output.close_step(cx)?{return Ok(false)}if cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_depth==0{return Ok(false)}cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);self.original_output=None;Ok(true)});
        let authority=match &original.result{Err(semio_plugin::reactor::original_actor_context::OriginalActorEntryFailure::Authority(error))=>Some(error.kind),_=>None};self.original_receipt.write(OriginalActorFixedCall{input:original.input,spent:original.receipt_spent,work_units_spent:original.work_units_spent,kind:semio_plugin::reactor::original_actor_context::OriginalActorFixedKind::Failure{authority}}, FRAME_SCALAR_RECEIPT_ESCROW).expect("same-worker original scalar receipt");original.result.is_ok_and(|complete|complete)
    }
    #[wasm_bindgen(js_name = pollAssetRequest)]
    pub fn poll_asset_request(&mut self) -> Result<String, JsValue> {
        self.ensure_live()?;
        if self.asset_fetch.is_none() {
            self.asset_fetch = self.host.as_ref().and_then(|host| host.runtime.take_renderer_asset_step());
        }
        let Some(owner) = self.asset_fetch.as_ref() else {
            return Ok("{\"available\":false}".to_string());
        };
        serde_json::to_string(&serde_json::json!({
            "available": true,
            "url": owner.url(),
            "inline": owner.owner().inline_source().is_some(),
            "referenceImage": matches!(owner.kind(), WorldAssetRequestKind::ReferenceImage),
            "transportRetry": owner.allows_transport_retry(),
            "responseByteCapacity": WORLD_ASSET_RESPONSE_BYTE_CAPACITY,
            "pageByteCapacity": WORLD_ASSET_RESPONSE_PAGE_BYTES
        }))
        .map_err(|error| js_error("asset-request-encode", &error.to_string()))
    }

    /// 📏️ Reports the retained inline source extent without copying it into the descriptor.
    #[wasm_bindgen(js_name = inlineAssetSourceLength)]
    pub fn inline_asset_source_length(&self) -> Result<usize, JsValue> {
        self.asset_fetch.as_ref().and_then(|owner| owner.owner().inline_source()).map(|source| source.bytes().len()).ok_or_else(|| js_error("asset-inline-source", "inline source is unavailable"))
    }

    /// 📄️ Copies at most one bounded source page while the request retains its original owner.
    #[wasm_bindgen(js_name = inlineAssetSourcePage)]
    pub fn inline_asset_source_page(&self, offset: usize, length: usize) -> Result<Vec<u8>, JsValue> {
        let source = self.asset_fetch.as_ref().and_then(|owner| owner.owner().inline_source()).ok_or_else(|| js_error("asset-inline-source", "inline source is unavailable"))?;
        if length == 0 || length > WORLD_ASSET_RESPONSE_PAGE_BYTES.div_ceil(3) * 4 { return Err(js_error("asset-inline-page", "inline source page exceeded its credits")); }
        let end = offset.checked_add(length).filter(|end| *end <= source.bytes().len()).ok_or_else(|| js_error("asset-inline-page", "inline source page exceeded its source"))?;
        Ok(source.bytes()[offset..end].to_vec())
    }

    #[wasm_bindgen(js_name = assetResponseCurrent)]
    pub fn asset_response_current(&self) -> bool {
        self.asset_fetch.as_ref().is_some_and(|owner| self.host.as_ref().is_some_and(|host| host.runtime.browser_renderer_asset_current(owner)))
    }

    #[wasm_bindgen(js_name = beginReferenceImage)]
    #[cfg(not(target_env = "p2"))]
    pub fn begin_reference_image(&self, width: u32, height: u32, digest: &str) -> Result<u8, JsValue> {
        let owner = self.asset_fetch.as_ref().ok_or_else(|| js_error("asset-request-state", "reference pixels arrived without an active request"))?;
        let host = self.host.as_ref().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?;
        host.runtime.begin_renderer_reference_image(owner, width, height, digest).map_err(|detail| js_error("reference-image-credits", detail))
    }

    #[wasm_bindgen(js_name = pushReferenceImageRows)]
    #[cfg(not(target_env = "p2"))]
    pub fn push_reference_image_rows(&self, offset: usize, pixels: &[u8]) -> Result<bool, JsValue> {
        let owner = self.asset_fetch.as_ref().ok_or_else(|| js_error("asset-request-state", "reference pixels arrived without an active request"))?;
        let host = self.host.as_ref().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?;
        host.runtime.push_renderer_reference_image_rows(owner, offset, pixels).map_err(|detail| js_error("reference-image-credits", detail))
    }

    #[wasm_bindgen(js_name = sealReferenceImage)]
    #[cfg(not(target_env = "p2"))]
    pub fn seal_reference_image(&self) -> Result<bool, JsValue> {
        let owner = self.asset_fetch.as_ref().ok_or_else(|| js_error("asset-request-state", "reference pixels arrived without an active request"))?;
        let host = self.host.as_ref().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?;
        host.runtime.seal_renderer_reference_image(owner).map_err(|detail| js_error("reference-image-credits", detail))
    }

    /// 📡️ Admits the declared response bytes. Answers `false` while the renderer is BUSY (its
    /// runtime locked, or its interaction state checked out by a live apply), leaving the request
    /// untouched for the caller to retry — see [`Self::seal_asset_response`] for why that is
    /// back-pressure and not a fault.
    #[wasm_bindgen(js_name = reserveAssetResponse)]
    pub fn reserve_asset_response(&mut self, byte_credits: usize) -> Result<bool, JsValue> {
        let owner = self.asset_fetch.as_mut().ok_or_else(|| js_error("asset-request-state", "asset response arrived without an active request"))?;
        let host = self.host.as_ref().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?;
        match host.runtime.reserve_renderer_asset_response(owner, byte_credits) {
            semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Granted => Ok(true),
            semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Busy => Ok(false),
            semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Refused(detail) => Err(js_error("asset-response-credits", detail)),
        }
    }

    #[wasm_bindgen(js_name = resetAssetResponseStep)]
    pub fn reset_asset_response_step(&mut self) -> Result<bool, JsValue> {
        let owner = self.asset_fetch.as_mut().ok_or_else(|| js_error("asset-request-state", "asset retry arrived without an active request"))?;
        let host = self.host.as_ref().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?;
        match host.runtime.reset_renderer_asset_response_step(owner) {
            semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Granted => Ok(true),
            semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Busy => Ok(false),
            semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Refused(detail) => Err(js_error("asset-response-retry", detail)),
        }
    }

    #[wasm_bindgen(js_name = pushAssetResponsePage)]
    pub fn push_asset_response_page(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        if bytes.len() > WORLD_ASSET_RESPONSE_PAGE_BYTES {
            return Err(js_error("asset-page-credits", "asset response page exceeded its fixed byte credits"));
        }
        let owner = self.asset_fetch.as_mut().ok_or_else(|| js_error("asset-request-state", "asset page arrived without an active request"))?;
        let page = WorldAssetResponsePage::try_from_owned(bytes.to_vec()).expect("page length was checked before bounded ownership transfer");
        match owner.owner_mut().push_page(page) {
            Ok(()) => Ok(()),
            Err(page) => {
                self.asset_blocked_page = Some(page);
                Err(js_error("asset-response-credits", "asset response exceeded its admitted page or byte credits"))
            }
        }
    }

    /// 📡️ Seals the streamed response and hands its owner back. Answers `false` when the renderer
    /// was momentarily BUSY — its runtime locked, or its interaction state checked out by a live apply
    /// — leaving the request exactly where it was so the caller can come back; the pump retries on the
    /// next macrotask. Only a real refusal throws.
    ///
    /// 🩸️ Both halves used to be fatal. A World3d surface whose GLB sealed into a live apply raised
    /// `asset-stream-fault`, which quarantines the WHOLE shell — a black canvas for a lock that was
    /// free a millisecond later, on every boot where a mesh happened to arrive mid-apply (ticket
    /// 26/09/17/WGPU-RENDERER-REACT-PARITY, `📓️w3d-world3d-glb-url-lane.md`). Sealing is not retried
    /// once it succeeded: the authority's witness refuses a second seal, so a retry that only owes the
    /// HANDBACK skips straight to it.
    #[wasm_bindgen(js_name = sealAssetResponse)]
    pub fn seal_asset_response(&mut self) -> Result<bool, JsValue> {
        let mut owner = self.asset_fetch.take().ok_or_else(|| js_error("asset-request-state", "asset seal arrived without an active request"))?;
        let Some(host) = self.host.as_ref() else {
            owner.begin_close();
            self.asset_blocked = Some(owner);
            return Err(js_error("worker-closed", "renderer host is unavailable"));
        };
        if !owner.owner().is_sealed() {
            match host.runtime.seal_renderer_asset_response(&mut owner) {
                semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Granted => {}
                semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Busy => {
                    self.asset_fetch = Some(owner);
                    return Ok(false);
                }
                semio_renderer_wgpu_asset_authority::RendererAssetSealStep::Refused(detail) => {
                    owner.begin_close();
                    self.asset_blocked = Some(owner);
                    return Err(js_error("asset-seal", detail));
                }
            }
        }
        match host.runtime.return_renderer_asset_owner(owner) {
            Ok(()) => Ok(true),
            Err(owner) => {
                self.asset_fetch = Some(owner);
                Ok(false)
            }
        }
    }

    #[wasm_bindgen(js_name = abortAssetResponse)]
    pub fn abort_asset_response(&mut self) -> Result<bool, JsValue> {
        let Some(mut owner) = self.asset_fetch.take() else { return Ok(true) };
        #[cfg(not(target_env = "p2"))]
        if let Some(host) = self.host.as_ref() {
            host.runtime.discard_staged_reference_image(owner.owner().token());
        }
        owner.begin_close();
        let Some(host) = self.host.as_ref() else {
            self.asset_fetch = Some(owner);
            return Ok(false);
        };
        match host.runtime.return_renderer_asset_owner(owner) {
            Ok(()) => Ok(true),
            Err(owner) => {
                self.asset_fetch = Some(owner);
                Ok(false)
            }
        }
    }

    #[wasm_bindgen(js_name = rejectAssetResponse)]
    pub fn reject_asset_response(&mut self, retryable: bool) -> Result<bool, JsValue> {
        let Some(owner) = self.asset_fetch.as_ref() else { return Ok(true) };
        let Some(host) = self.host.as_ref() else {
            let mut owner = self.asset_fetch.take().expect("checked asset owner");
            owner.begin_close();
            self.asset_blocked = Some(owner);
            return Err(js_error("worker-closed", "renderer host is unavailable"));
        };
        if !host.runtime.reject_renderer_asset(owner, retryable) {
            return Ok(false);
        }
        let mut owner = self.asset_fetch.take().expect("checked asset owner");
        #[cfg(not(target_env = "p2"))]
        host.runtime.discard_staged_reference_image(owner.owner().token());
        owner.begin_close();
        match host.runtime.return_renderer_asset_owner(owner) {
            Ok(()) => Ok(true),
            Err(owner) => {
                self.asset_blocked = Some(owner);
                Ok(true)
            }
        }
    }

    /// 🔢️ The host's frame generation names ITS OWN input state and must be monotonic: every
    /// event in this batch already advanced it through `enqueue_host_event`, and a frame build,
    /// a presentation witness and a raster witness are all pinned to it.
    ///
    /// 🩸️ This used to ASSIGN the UI isolate's batch counter, which is a different sequence and
    /// routinely lower — so the host's generation moved backwards on most batches, the in-flight
    /// frame build was superseded against a generation it had never been admitted at, and no
    /// build ever completed. Measured on 6118 as `frame build superseded: session generation
    /// Generation(21) != requested Generation(20)` once per batch, with `render begin` frozen at
    /// its seven boot surfaces (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
    /// `📓️wgpu-runtime-mailbox-dispatch-2026-09-13.md`).
    #[wasm_bindgen(js_name = enqueueBatch)]
    pub fn enqueue_batch(&mut self, events_json: &str, generation: u64) -> Result<(), JsValue> {
        self.ensure_live()?;
        if events_json.len() > MESSAGE_BYTE_CAPACITY {
            return Err(js_error("message-credits", "frame message exceeds the hard byte cap"));
        }
        if generation < self.latest_generation {
            return Ok(());
        }
        self.latest_generation = generation;
        let mut latency = semio_renderer_wgpu_host_base::frame_latency::FrameLatencyTimer::start(semio_renderer_wgpu_host_base::frame_latency::FrameLatencyAuthority::browser_input_batch(generation), semio_renderer_wgpu_host_base::frame_latency::FrameLatencyStage::WireApply, 1);
        let batch: BrowserBatch = serde_json::from_str(events_json).map_err(|error| js_error("message-decode", &error.to_string()))?;
        latency.set_work_items(batch.events.len());
        if !batch.within_item_credits() {
            return Err(js_error("message-items", "frame message exceeds hard item credits"));
        }
        let discrete_commits = self.preflight_host_events(batch.events.iter())?;
        let metrics = batch.events.iter().filter(|event| matches!(event, BrowserWireEvent::Resize { .. })).count();
        let events = discrete_commits.saturating_add(batch.events.iter().filter(|event| matches!(event, BrowserWireEvent::PointerMove { .. } | BrowserWireEvent::Wheel { .. })).count());
        let host = self.host.as_mut().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?;
        if !host.prepare_browser_events(events, metrics) {
            return Err(js_error("downstream-credits", "frame message cannot be admitted atomically into the host mailbox"));
        }
        for event in batch.events {
            self.apply_wire_event(event)?;
        }
        if let Some(host) = self.host.as_mut() {
            host.scheduler.invalidate(InvalidationReason::INPUT_STATE);
        }
        Ok(())
    }

    /// ♻️ Child frame aliases and checked-out output return before the same admitted native authorities close.
    #[wasm_bindgen(js_name=closeOriginalFrame)]
    pub fn close_original_frame(&mut self,operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64)->bool{
        let input=original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);let mut recipient=Default::default();
        let Some(source)=self.original_frame.as_mut()else{return false};
        let mut close=BrowserFrameClose{host:&mut self.host,original_output:&mut self.original_output,original_failure_output:&mut self.original_failure_output,retired_host:&mut self.retired_host,text_streams:&mut self.text_streams,text_bytes:&mut self.text_bytes,close_phase:&mut self.close_phase,asset_fetch:&mut self.asset_fetch,asset_blocked:&mut self.asset_blocked,asset_blocked_page:&mut self.asset_blocked_page};
        let original=source.dispatch_cleanup_step(input,semio_framework_job::StepBudget::new(fuel,deadline_us,input.grant),&mut recipient,original_frame_now_us,|cx|close.close_step_on_original(cx));
        let authority=match &original.result{Err(semio_plugin::reactor::original_actor_context::OriginalActorEntryFailure::Authority(error))=>Some(error.kind),_=>None};
        self.original_receipt.write(OriginalActorFixedCall{input:original.input,spent:original.receipt_spent,work_units_spent:original.work_units_spent,kind:semio_plugin::reactor::original_actor_context::OriginalActorFixedKind::Failure{authority}}, FRAME_SCALAR_RECEIPT_ESCROW).expect("same-worker original scalar receipt");
        original.result.is_ok_and(|complete|complete)
    }
    #[wasm_bindgen(js_name=closeOriginalFrameContext)]
    pub fn close_original_frame_context(&mut self,operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64)->bool{
        let input=original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);
        let original=self.original_frame.as_mut().expect("original frame entry available").close_step(input,semio_framework_job::StepBudget::new(fuel,deadline_us,input.grant));
        let reply=semio_framework_actor::retained_context::OriginalActorCloseReply::borrow_original(&original);self.original_receipt.write_close(&reply, FRAME_SCALAR_RECEIPT_ESCROW).expect("same-worker original close scalar receipt");reply.complete
    }
    /// 🧵️ A decoder opportunity borrows the exact issued original frame input and returns one fixed scalar receipt.
    #[wasm_bindgen(js_name = assetDecodeStep)]
    pub fn asset_decode_step(&mut self, operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64) -> Result<u8, JsValue> {
        self.ensure_live()?;
        let input = original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);
        let mut recipient = Default::default();
        let host = self.host.as_ref().ok_or_else(|| js_error("closed", "asset decoder has no live host"))?;
        let original = self.original_frame.as_mut().expect("original frame entry available").dispatch_value_step(input,semio_framework_job::StepBudget::new(fuel,deadline_us,input.grant),&mut recipient,original_frame_now_us,|cx| {
            let turn = host.runtime.asset_decode_step(cx)?;
            let kind = match turn.kind { RendererAssetDecodeTurnKind::Pending => 0, RendererAssetDecodeTurnKind::Idle => 1, RendererAssetDecodeTurnKind::Published => 2, RendererAssetDecodeTurnKind::Cancelled => 3, RendererAssetDecodeTurnKind::Fault => 4 };
            Ok::<u8, semio_framework_job::OriginalTurnFailure>(kind | if turn.pending { 8 } else { 0 })
        });
        let authority = match &original.result { Err(semio_plugin::reactor::original_actor_context::OriginalActorEntryFailure::Authority(error)) => Some(error.kind), _ => None };
        self.original_receipt.write(OriginalActorFixedCall { input:original.input, spent:original.receipt_spent, work_units_spent:original.work_units_spent, kind:semio_plugin::reactor::original_actor_context::OriginalActorFixedKind::Failure { authority } }, FRAME_SCALAR_RECEIPT_ESCROW).expect("same-worker original scalar receipt");
        match original.result { Ok(status) => Ok(status), Err(semio_plugin::reactor::original_actor_context::OriginalActorEntryFailure::Semantic) => Ok(8), Err(_) => Err(js_error("original-decoder-source", "original decoder retains its complete native failure")) }
    }

    /// 🎞️ A live frame build and an unapplied runtime completion each owe the shell another
    /// frame. Without them a settled browser shell ticks only on input, so a build that needed
    /// a second step never got one and a queued `DispatchEvents` was never pumped
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-runtime-mailbox-dispatch-2026-09-13.md`).
    pub fn tick(&mut self,_timestamp_ms:f64,_sequence:u64,generation:u64,operation:u64,business_generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64,cancelled:bool)->Result<u8,JsValue>{
        let _latency = semio_renderer_wgpu_host_base::frame_latency::FrameLatencyTimer::start(semio_renderer_wgpu_host_base::frame_latency::FrameLatencyAuthority::browser_input_batch(generation), semio_renderer_wgpu_host_base::frame_latency::FrameLatencyStage::WorkerTick, 1);
        self.ensure_live()?;
        self.flush_hub_document_event();
        if generation != self.latest_generation {
            return Err(js_error("generation-mismatch", "frame tick generation does not match admitted input"));
        }
        let input=original_frame_input(operation,business_generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);
        let mut recipient=Default::default();
        let entry=self.original_frame.as_mut().expect("original frame entry available");
        if entry.original_job_refusal().is_some()||entry.original_fault().is_some(){
            let original=entry.publish_failure_call(input,semio_framework_job::StepBudget::new(fuel,deadline_us,input.grant),&mut recipient,original_frame_now_us);
            let authority=match &original.result{Err(semio_framework_actor::retained_context::OriginalActorCallError::Authority(error))=>Some(error.kind),_=>None};
            self.original_receipt.write(OriginalActorFixedCall{input:original.input,spent:original.receipt_spent,work_units_spent:original.work_units_spent,kind:semio_plugin::reactor::original_actor_context::OriginalActorFixedKind::Failure{authority}}, FRAME_SCALAR_RECEIPT_ESCROW).expect("same-worker original scalar receipt");
            return match original.result{Ok(Some(descriptor))=>{self.original_failure_output=Some(descriptor);Ok(2)},Ok(None)=>Ok(0),Err(_)=>Err(js_error("original-frame-failure-publication","original failure publication retains its native cause"))};
        }
        let host = self.host.as_mut().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?;
        let original=self.original_frame.as_mut().expect("original frame entry available").dispatch_value_step(input,semio_framework_job::StepBudget::new(fuel,deadline_us,input.grant),&mut recipient,original_frame_now_us,|cx|{if let Some(output)=self.original_output.as_mut(){let pending=(!host.events.is_empty()&&!host.runtime.board_dispatch_blocked())||host.runtime.has_runnable_applies();host.presenter.note_pending_input(pending);if semio_renderer_wgpu_host_plumbing::browser_original_output::browser_output_input_turn(&mut self.output_input_turn,pending,host.presenter.holds_presented_input_publication()){host.pump_frame_inputs(cx)?;return Ok(0)}return output.advance(cx).map(|ready|if ready{1}else{0})}if cancelled&&!cx.is_cancelled(){let grant=cx.retained_grant();if let Some(progress)=cx.borrowed_original_cancel_token()?.signal_cancelled_flag_step(grant){cx.consume_retained(progress)?;cx.consume_fuel(progress.copied_items as u64)}}let Some(outcome)=host.redraw_offscreen_worker(cx)?else{return Ok(0)};let text_fault=host.runtime.take_text_fault();let frame_fault=host.runtime.take_frame_fault();let fault_code=if text_fault.is_some(){"text-input-failed"}else if frame_fault.is_some(){"frame-credits"}else{"present-failed"};let present_fault=host.present_fault.take().or(text_fault).or(frame_fault);let recovery_faulted=host.runtime.board_recovery_faulted();let continue_frame=!recovery_faulted&&(host.runtime.has_pending_icon_svg_preview()||host.runtime.has_pending_board_cache_retirement_work()||host.runtime.has_pending_board_receipt_work())||!host.presenter.awaiting_runtime()&&(host.runtime.has_progressable_applies()||!recovery_faulted&&(host.runtime.has_pending_text_work()||host.runtime.has_pending_world3d_work()||host.runtime.has_pending_raster_selection_work()||host.runtime.has_pending_settle())||host.frame_build.has_live_session()||host.presenter.has_pending_presentation());let output=BrowserTickOutput{presentation_generation:generation,media_slots:BrowserMediaOutput::Snapshot(outcome.media_slots),cursor:outcome.cursor_css,fullscreen:host.platform_fullscreen.take(),unsaved:host.host_unsaved(),request_frame:continue_frame||semio_renderer_wgpu_host_winit::os_host::component_surface_close_occupied(),next_deadline_delay_ms:host.scheduler.next_deadline().map(|deadline|((deadline.due-host.clock.now_seconds())*1000.0).max(0.0)).filter(|delay|delay.is_finite()),continue_frame,progress:1.0,quarantined:present_fault.is_some(),fault_code:present_fault.as_ref().map(|_|fault_code),fault_detail:present_fault};self.original_output=Some(OriginalBrowserOutput::new(output));Ok(0)});
        let authority=match &original.result{Err(semio_plugin::reactor::original_actor_context::OriginalActorEntryFailure::Authority(error))=>Some(error.kind),_=>None};
        self.original_receipt.write(OriginalActorFixedCall{input:original.input,spent:original.receipt_spent,work_units_spent:original.work_units_spent,kind:semio_plugin::reactor::original_actor_context::OriginalActorFixedKind::Failure{authority}}, FRAME_SCALAR_RECEIPT_ESCROW).expect("same-worker original scalar receipt");
        match original.result{Ok(status)=>Ok(status),Err(semio_plugin::reactor::original_actor_context::OriginalActorEntryFailure::Semantic)=>Ok(0),Err(_)=>Err(js_error("original-frame-failure","original frame producer retains its complete native failure"))}
    }
}

#[wasm_bindgen]
impl BrowserRendererWorker {
    #[wasm_bindgen(js_name = closeStep)]
    pub fn close_step(&mut self) -> Result<bool, JsValue> {
        Ok(self.host.is_none()&&self.retired_host.is_none()&&self.asset_fetch.is_none()&&self.asset_blocked.is_none()&&self.asset_blocked_page.is_none()&&self.close_phase==6)
    }


    fn ensure_live(&self) -> Result<(), JsValue> {
        if self.close_phase != 0 || self.host.is_none() {
            return Err(js_error("worker-closing", "renderer Worker no longer admits work"));
        }
        if let Some(detail) = self.quarantined.as_ref() {
            return Err(js_error("worker-quarantined", detail));
        }
        Ok(())
    }

    fn apply_wire_event(&mut self, event: BrowserWireEvent) -> Result<(), JsValue> {
        if let Some(dispatch) = stateless_dispatch(&event) {
            return self.dispatch(dispatch);
        }
        match event {
            BrowserWireEvent::Resize { width, height, dpr } => {
                self.host.as_mut().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?.handle_metrics(WindowMetrics { physical: PhysicalSize::new(width, height), scale_factor: dpr })
            }
            BrowserWireEvent::HubDocumentStatus { document_key, remote } => self.admit_hub_document_event(PendingHubDocumentEvent::Status(document_key, remote))?,
            BrowserWireEvent::HubDocumentClose { document_key } => self.admit_hub_document_event(PendingHubDocumentEvent::Close(document_key))?,
            BrowserWireEvent::TextChunk { stream_id, target, text, total_bytes, final_, cursor } => {
                if text.len() > 4 * 1024 {
                    return Err(js_error("text-chunk-credits", "text chunk exceeds the Worker hard cap"));
                }
                let slot = if let Some(slot) = self.text_streams.iter().position(|entry| entry.as_ref().is_some_and(|stream| stream.stream_id == stream_id)) {
                    slot
                } else {
                    let slot = self.text_streams.iter().position(Option::is_none).ok_or_else(|| js_error("text-stream-credits", "too many incomplete text streams"))?;
                    self.text_streams[slot] = Some(PendingText { stream_id, target, declared_bytes: total_bytes, bytes: 0 });
                    if matches!(target, TextTarget::Text | TextTarget::Paste | TextTarget::PasteImageDataUrl) {
                        let target = match target {
                            TextTarget::Text => ui_render::TextEditTarget::Text,
                            TextTarget::Paste => ui_render::TextEditTarget::Paste,
                            TextTarget::PasteImageDataUrl => ui_render::TextEditTarget::PasteImageDataUrl,
                            TextTarget::ImeUpdate | TextTarget::ImeCommit => unreachable!(),
                        };
                        self.dispatch(DispatchEvent::TextEditStart { stream: stream_id, target, declared_bytes: total_bytes })?;
                    }
                    slot
                };
                let protocol_error = self.text_streams[slot].as_ref().and_then(|stream| {
                    if stream.target != target {
                        Some(("text-stream-target", "text stream target changed before completion"))
                    } else if stream.declared_bytes != total_bytes {
                        Some(("text-stream-bytes", "text stream byte declaration changed before completion"))
                    } else {
                        None
                    }
                });
                if let Some((code, detail)) = protocol_error {
                    self.abort_text_stream(slot, stream_id)?;
                    return Err(js_error(code, detail));
                }
                if matches!(target, TextTarget::ImeUpdate | TextTarget::ImeCommit) && !final_ {
                    return Err(js_error("ime-chunk-credits", "IME payload must fit one bounded text chunk"));
                }
                let stream = self.text_streams[slot].as_mut().expect("fixed stream slot is occupied");
                stream.bytes = stream.bytes.saturating_add(text.len());
                self.text_bytes = self.text_bytes.saturating_add(text.len());
                if self.text_bytes > TEXT_BYTE_CAPACITY {
                    self.abort_text_stream(slot, stream_id)?;
                    return Err(js_error("text-stream-bytes", "segmented text operations exceeded Worker byte credits"));
                }
                let stream_overflow = stream.bytes > stream.declared_bytes;
                if stream_overflow {
                    self.abort_text_stream(slot, stream_id)?;
                    return Err(js_error("text-stream-bytes", "segmented text operation exceeded its declared byte credits"));
                }
                match target {
                    TextTarget::Text | TextTarget::Paste | TextTarget::PasteImageDataUrl => self.dispatch(DispatchEvent::TextEditChunk { stream: stream_id, text })?,
                    TextTarget::ImeUpdate => {
                        if final_ {
                            self.dispatch(DispatchEvent::Ime(ImeEvent::Update { text, cursor: cursor.unwrap_or(0) }))?;
                        }
                    }
                    TextTarget::ImeCommit => {
                        if final_ {
                            self.dispatch(DispatchEvent::Ime(ImeEvent::Commit { text }))?;
                        }
                    }
                }
                if final_ {
                    let stream = self.text_streams[slot].take().expect("fixed stream slot is occupied");
                    self.text_bytes = self.text_bytes.saturating_sub(stream.bytes);
                    if matches!(stream.target, TextTarget::Text | TextTarget::Paste | TextTarget::PasteImageDataUrl) {
                        self.dispatch(DispatchEvent::TextEditCommit { stream: stream_id })?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn admit_hub_document_event(&mut self, event: PendingHubDocumentEvent) -> Result<(), JsValue> {
        let document_key = event.document_key();
        if document_key.is_empty() || document_key.len() > 512 || document_key.chars().any(char::is_control) {
            return Err(js_error("hub-status-key", "hub document status key is invalid"));
        }
        self.hub_status_events.retain(|pending| pending.document_key() != document_key);
        if self.hub_status_events.len() < HUB_STATUS_EVENT_CAPACITY {
            self.hub_status_events.push_back(event);
        }
        self.flush_hub_document_event();
        Ok(())
    }

    fn flush_hub_document_event(&mut self) {
        let Some(event) = self.hub_status_events.front() else { return };
        let Some(host) = self.host.as_mut() else { return };
        let admitted = match event {
            PendingHubDocumentEvent::Status(document_key, remote) => host.runtime.publish_hub_document_status(document_key.clone(), remote.clone()),
            PendingHubDocumentEvent::Close(document_key) => host.runtime.retire_hub_document_status(document_key),
        };
        if admitted {
            self.hub_status_events.pop_front();
            host.scheduler.invalidate(InvalidationReason::INPUT_STATE);
        }
    }

    fn dispatch(&mut self, event: DispatchEvent) -> Result<(), JsValue> {
        let host = self.host.as_mut().ok_or_else(|| js_error("worker-closed", "renderer host is unavailable"))?;
        match host.enqueue_browser_event(event) {
            ui_host::EnqueueOutcome::Accepted => Ok(()),
            _ => Err(js_error("downstream-credits", "host mailbox refused an admitted browser event")),
        }
    }

    fn abort_text_stream(&mut self, slot: usize, stream_id: u64) -> Result<(), JsValue> {
        if let Some(stream) = self.text_streams[slot].take() {
            self.text_bytes = self.text_bytes.saturating_sub(stream.bytes);
            if matches!(stream.target, TextTarget::Text | TextTarget::Paste | TextTarget::PasteImageDataUrl) {
                self.dispatch(DispatchEvent::TextEditAbort { stream: stream_id })?;
            }
        }
        Ok(())
    }

    fn preflight_host_events<'a>(&self, events: impl Iterator<Item = &'a BrowserWireEvent>) -> Result<usize, JsValue> {
        let mut streams: [Option<PendingText>; TEXT_STREAM_CAPACITY] =
            std::array::from_fn(|index| self.text_streams[index].as_ref().map(|stream| PendingText { stream_id: stream.stream_id, target: stream.target, declared_bytes: stream.declared_bytes, bytes: stream.bytes }));
        let mut reserved_bytes = streams.iter().flatten().map(|stream| stream.declared_bytes).sum::<usize>();
        let mut count = 0usize;
        for event in events {
            match event {
                BrowserWireEvent::PointerMove { .. } | BrowserWireEvent::Wheel { .. } | BrowserWireEvent::Resize { .. } | BrowserWireEvent::HubDocumentStatus { .. } | BrowserWireEvent::HubDocumentClose { .. } => {}
                BrowserWireEvent::TextChunk { stream_id, target, text, total_bytes, final_, .. } => {
                    if text.len() > 4 * 1024 {
                        return Err(js_error("text-chunk-credits", "text chunk exceeds the Worker hard cap"));
                    }
                    if matches!(target, TextTarget::ImeUpdate | TextTarget::ImeCommit) && !final_ {
                        return Err(js_error("ime-chunk-credits", "IME payload must fit one bounded text chunk"));
                    }
                    let slot = match streams.iter().position(|stream| stream.as_ref().is_some_and(|stream| stream.stream_id == *stream_id)) {
                        Some(slot) => slot,
                        None => {
                            let slot = streams.iter().position(Option::is_none).ok_or_else(|| js_error("text-stream-credits", "too many incomplete text streams"))?;
                            reserved_bytes = reserved_bytes.saturating_add(*total_bytes);
                            if reserved_bytes > TEXT_BYTE_CAPACITY {
                                return Err(js_error("text-stream-bytes", "segmented text operations exceeded Worker byte credits"));
                            }
                            streams[slot] = Some(PendingText { stream_id: *stream_id, target: *target, declared_bytes: *total_bytes, bytes: 0 });
                            if matches!(target, TextTarget::Text | TextTarget::Paste | TextTarget::PasteImageDataUrl) {
                                count += 1;
                            }
                            slot
                        }
                    };
                    let stream = streams[slot].as_mut().expect("preflight stream");
                    if stream.target != *target || stream.declared_bytes != *total_bytes {
                        return Err(js_error("text-stream-protocol", "text stream descriptor changed before completion"));
                    }
                    stream.bytes = stream.bytes.saturating_add(text.len());
                    if stream.bytes > stream.declared_bytes {
                        return Err(js_error("text-stream-bytes", "segmented text operation exceeded its declared byte credits"));
                    }
                    count += 1;
                    if *final_ {
                        reserved_bytes = reserved_bytes.saturating_sub(stream.declared_bytes);
                        streams[slot] = None;
                        if matches!(target, TextTarget::Text | TextTarget::Paste | TextTarget::PasteImageDataUrl) {
                            count += 1;
                        }
                    }
                }
                BrowserWireEvent::AccessibilityFocus { window_id, node_key, .. } | BrowserWireEvent::AccessibilityBlur { window_id, node_key, .. } | BrowserWireEvent::AccessibilityActivate { window_id, node_key, .. } => {
                    if !accessibility_address_within_credits(window_id, node_key) {
                        return Err(js_error("accessibility-address", "accessibility address is outside fixed identity credits"));
                    }
                    count += 1;
                }
                BrowserWireEvent::AccessibilityValue { window_id, node_key, value, .. } => {
                    if !accessibility_address_within_credits(window_id, node_key) || value.encode_utf16().count() > 1024 {
                        return Err(js_error("accessibility-address", "accessibility value or address is outside fixed credits"));
                    }
                    count += 1;
                }
                _ => count += 1,
            }
        }
        Ok(count)
    }
}

//#endregion 🧵️Runtime

//#region 🚀️Boot
#[wasm_bindgen]
pub struct BrowserRendererBootstrap {
    gpu: Option<GpuContext>,
    plugins: JsValue,
    plugin_filter: String,
    /// 📐️ PHYSICAL (device) canvas extent — what the GPU surface is configured with. Layout never
    /// sees it; `dpr` divides it into the logical extent the shell and every chrome constant use.
    width: u32,
    height: u32,
    dpr: f32,
    wake: js_sys::Function,
    atlas: Option<FontAtlas>,
    icons: Option<IconAtlas>,
    entries: Option<Vec<ProgramBridgeEntry>>,
    shell: Option<ShellState>,
    phase: u8,
    original_frame:Option<Box<semio_plugin::reactor::original_actor_context::OriginalActorGuestEntry>>,
    original_receipt:semio_plugin::reactor::original_actor_context::OriginalActorFixedReceipt,
}

#[wasm_bindgen]
impl BrowserRendererBootstrap {
    /// 🌱️ The initiating frame stock registers the UI arena here, before the shell boot builds its first UI value.
    #[wasm_bindgen(js_name=admitOriginalFrame)]
    pub fn admit_original_frame(&mut self,operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64)->bool{
        let input=original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);
        admit_original_frame_turn(self.original_frame.as_mut().expect("original frame entry available"),&mut self.original_receipt,input,fuel,deadline_us)
    }
    /// 📤️ Lends the native guarded admission frame without copying its custody.
    #[wasm_bindgen(js_name=admitOriginalFrameOwned)]
    pub fn admit_original_frame_owned(&mut self,operation:u64,generation:u64,epoch:u64,items:usize,copy:usize,capacity:usize,release:usize,depth:usize,fuel:u64,deadline_us:u64)->Result<u64,JsValue>{let input=original_frame_input(operation,generation,epoch,items,copy,capacity,release,depth,fuel,deadline_us);admit_original_frame_owned_turn(self.original_frame.as_mut().ok_or_else(||js_error("original-frame-admission","original frame entry absent"))?,input,fuel,deadline_us)}
    #[wasm_bindgen(js_name=originalFrameReceiptScalar)]
    pub fn original_frame_receipt_scalar(&self,index:usize)->Result<u64,JsValue>{original_receipt_scalar(&self.original_receipt,index)}
    #[wasm_bindgen(js_name=originalFrameReceiptRefusal)]
    pub fn original_frame_receipt_refusal(&self)->u8{self.original_receipt.bytes()[6]}
    /// 📤️ Exposes only the prepared and guarded original Source header loan.
    #[wasm_bindgen(js_name=exposeOriginalFrameHeader)]
    pub fn expose_original_frame_header(&mut self)->Result<u64,JsValue>{self.original_frame.as_mut().ok_or_else(||js_error("original-frame-header","original frame entry absent"))?.expose_source_header().map_err(|error|js_error("original-frame-header",&error.to_string()))}
    /// 📥️ Returns the exact physical loan; paid Source acceptance remains a later turn.
    #[wasm_bindgen(js_name=releaseOriginalFrameHeader)]
    pub fn release_original_frame_header(&mut self,pointer:u32,length:u32)->Result<bool,JsValue>{let entry=self.original_frame.as_mut().ok_or_else(||js_error("original-frame-header","original frame entry absent"))?;let source=entry.release_source_header(pointer as usize,length as usize).map_err(|error|js_error("original-frame-header",&error.to_string()))?;if source{return Ok(true)}entry.release_bootstrap_header(pointer as usize,length as usize).map_err(|error|js_error("original-frame-header",&error.to_string()))}

    pub fn step(&mut self) -> Result<String, JsValue> {
        let started_at = worker_now_ms();
        let phase = match self.phase {
            0 => {
                let mut atlas = FontAtlas::shaped_default();
                atlas.set_raster_scale(self.dpr);
                self.atlas = Some(atlas);
                BootPhase { stage: "font-atlas", progress: 0.1, shell_boot: false, complete: false }
            }
            1 => {
                if semio_renderer_wgpu_icon_host::icon_atlas_source_count() > ICON_SOURCE_CAPACITY {
                    return Err(js_error("icon-credits", "icon atlas source count exceeds the Worker boot cap"));
                }
                self.icons = Some(semio_renderer_wgpu_icon_host::build_icon_atlas_scaled(self.dpr));
                BootPhase { stage: "icon-atlas", progress: 0.25, shell_boot: false, complete: false }
            }
            2 => {
                self.gpu.as_mut().expect("bootstrap GPU exists").upload_font_atlas(self.atlas.as_ref().expect("bootstrap atlas exists"));
                BootPhase { stage: "font-upload", progress: 0.35, shell_boot: false, complete: false }
            }
            3 => {
                self.gpu.as_mut().expect("bootstrap GPU exists").upload_icon_atlas(self.icons.as_ref().expect("bootstrap icons exist"));
                BootPhase { stage: "icon-upload", progress: 0.45, shell_boot: false, complete: false }
            }
            4 => {
                self.entries = Some(filter_plugins(parse_plugin_entries(self.plugins.clone()).map_err(|error| js_error("plugin-parse", &error.to_string()))?, &self.plugin_filter));
                BootPhase { stage: "plugin-parse", progress: 0.55, shell_boot: false, complete: false }
            }
            5 => {
                let (locale, terminology) = semio_renderer_wgpu_shell_prefs::shell_language_axes().map_err(|error| js_error("language-authority", &error))?;
                let mut shell = ShellState::new(self.entries.take().expect("bootstrap plugin entries exist"), self.plugin_filter.clone(), locale, terminology);
                shell.chrome.screen_w = self.width.max(1) as f32 / self.dpr.max(f32::MIN_POSITIVE);
                shell.chrome.screen_h = self.height.max(1) as f32 / self.dpr.max(f32::MIN_POSITIVE);
                self.shell = Some(shell);
                BootPhase { stage: "shell-construct", progress: 0.65, shell_boot: false, complete: false }
            }
            6 => BootPhase { stage: "shell-boot", progress: 0.7, shell_boot: true, complete: false },
            _ => BootPhase { stage: "runtime-ready", progress: 0.95, shell_boot: false, complete: true },
        };
        if self.phase != 6 {
            self.phase = self.phase.saturating_add(1);
        }
        let elapsed_us = ((worker_now_ms() - started_at).max(0.0) * 1000.0).min(f64::from(u32::MAX)) as u32;
        let output = BrowserBootStepOutput { stage: phase.stage, progress: phase.progress, shell_boot: phase.shell_boot, complete: phase.complete, elapsed_us };
        serde_json::to_string(&output).map_err(|error| js_error("boot-step-encode", &error.to_string()))
    }

    #[wasm_bindgen(js_name = bootShell)]
    pub fn boot_shell(mut self) -> js_sys::Promise {
        semio_framework_async::browser::future_to_promise(async move {
            if self.phase != 6 {
                return Err(js_error("boot-phase", "shell boot requested outside its owned phase"));
            }
            web_sys::console::log_1(&wasm_bindgen::JsValue::from_str("[TRACE] wgpu-worker boot_shell enter"));
            declare_boot_subphase("shell-boot:select-program", "enter", 0.0);
            let started = worker_now_ms();
            let result = semio_renderer_wgpu_shell_actions::ActionsCtx::of(self.shell.as_mut().expect("bootstrap shell exists")).boot().await;
            let elapsed = (worker_now_ms() - started).max(0.0);
            declare_boot_subphase("shell-boot:select-program", "leave", elapsed);
            web_sys::console::log_1(&wasm_bindgen::JsValue::from_str(&format!("[TRACE] wgpu-worker boot_shell leave {elapsed:.0} ms")));
            result.map_err(|error| js_error("shell-boot", &error.to_string()))?;
            self.phase = 7;
            Ok(JsValue::from(self))
        })
    }

    pub fn finish(mut self) -> Result<BrowserRendererWorker, JsValue> {
        if self.phase < 7 {
            return Err(js_error("boot-phase", "renderer bootstrap is incomplete"));
        }
        let atlas = self.atlas.take().expect("bootstrap atlas exists");
        let icons = self.icons.take().expect("bootstrap icons exist");
        let shell = self.shell.take().expect("bootstrap shell exists");
        let runtime = RuntimeMailbox::new(AppRuntime {
            atlas,
            icons,
            icon_rebuild: None,
            icon_raster_scale: self.dpr,
            interaction: Some(AppInteractionState {
                shell,
                input: InputState::<ActionDescriptor>::default(),
                theme: Theme::default(),
                theme_dark: semio_renderer_wgpu_host_base::appearance_is_dark("system"),
                last_pointer_x: 0.0,
                last_pointer_y: 0.0,
                pointer_down: false,
                pointer_button: 0,
                pointer_capture: semio_renderer_wgpu_shell_input::PointerCapture::default(),
        pending_board_pointer: None,
                modifiers: PointerModifiers::default(),
                space_pressed: false,
                wheel_zoom_deadline_ms: 0.0,
                text_streams: std::array::from_fn(|_| None),
                text_fault: None,
                frame_fault: None,
                text_cancel_pending: false,
                last_sync_pump_ms: 0.0,
            }),
            checkout: semio_renderer_wgpu_mailbox_core::InteractionCheckoutLedger::default(),
            draw: DrawList::default(),
            overlay: DrawList::default(),
            pending_frame_deferred: None,
            frame_actions: semio_renderer_wgpu_frame_actions::FrameActionOwners::default(),
        });
        let token = OffscreenPresentToken::mint_for_dedicated_worker().map_err(|error| js_error("worker-capability", error))?;
        let presenter = AppPresenter::for_offscreen(self.gpu.take().expect("bootstrap GPU exists"), runtime.clone(), token);
        let mut host = semio_renderer_wgpu_host_winit::os_host::OsHost::new(runtime, presenter, semio_renderer_wgpu_frame_job::frame_authority::FRAME_BOOTSTRAP_ROOT_GRANT);
        let runtime_wake = self.wake.clone();
        host.runtime.set_waker(Rc::new(move || {
            let _ = runtime_wake.call0(&JsValue::NULL);
        }));
        host.scheduler.invalidate(InvalidationReason::STRUCTURE);
        Ok(BrowserRendererWorker {
            host: Some(host),
            original_frame:self.original_frame.take(),
            original_receipt:std::mem::replace(&mut self.original_receipt,semio_plugin::reactor::original_actor_context::OriginalActorFixedReceipt::empty()),
            original_output:None,
            output_input_turn:true,
            original_failure_output:None,
            retired_host: None,
            text_streams: std::array::from_fn(|_| None),
            text_bytes: 0,
            latest_generation: 0,
            quarantined: None,
            close_phase: 0,
            asset_fetch: None,
            asset_blocked: None,
            asset_blocked_page: None,
            hub_status_events: VecDeque::with_capacity(HUB_STATUS_EVENT_CAPACITY),
        })
    }
}

/// 💥️ Routes a Rust panic in the frame Worker to `console.error`, ONCE, at boot.
///
/// ⚖️ `wasm32-unknown-unknown` has no stderr, and this crate installed no hook: a panic aborted the
/// wasm instance with no message at all, and the only visible consequence was the NEXT call into a
/// `#[wasm_bindgen] &mut self` method failing with `recursive use of an object detected which would
/// lead to unsafe aliasing in rust` — the poisoned borrow the aborted call left behind. Measured on
/// 6118: a marquee release on the World3d preview killed the renderer with exactly that message and
/// nothing else, and every later pointer, wheel and key was silently dead
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-world3d-interaction-2026-09-13.md`).
///
/// This is the same class of defect as the 27 dead `eprintln!` traces
/// (`📓️wgpu-input-hit-runtime-2026-09-13.md` §3) and is fixed the same way: report it where the
/// Worker can actually be heard.
///
/// 🧭️ A wasm panic's own `PanicInfo` names the file the ALLOCATOR panicked in
/// (`raw_vec/mod.rs:28: capacity overflow`), never the code that asked — a bare message
/// that cannot be acted on. A JS `Error` minted here captures the whole live call stack,
/// and a debug renderer build keeps its name section, so the stack names the Rust
/// functions (ticket 26/09/17/WGPU-RENDERER-REACT-PARITY,
/// `📓️w3a-asset-decoder-boot-fault.md`).
fn install_worker_panic_trace() {
    use std::sync::Once;
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let witness = js_sys::Error::new("wgpu-worker panic stack");
            let stack = js_sys::Reflect::get(&witness, &wasm_bindgen::JsValue::from_str("stack")).unwrap_or_else(|_| wasm_bindgen::JsValue::from_str("<stack unavailable>"));
            web_sys::console::error_2(&wasm_bindgen::JsValue::from_str(&format!("wgpu-worker panicked: {info}")), &stack);
            previous(info);
        }));
    });
}

#[wasm_bindgen(js_name = semioWgpuWorkerBootstrap)]
pub fn semio_wgpu_worker_bootstrap(canvas: web_sys::OffscreenCanvas, plugins: JsValue, plugin_filter: String, width: u32, height: u32, dpr: f32, wake: js_sys::Function) -> js_sys::Promise {
    semio_framework_async::browser::future_to_promise(async move {
        install_worker_panic_trace();
        if web_sys::window().is_some() {
            return Err(js_error("ui-isolate-forbidden", "the frame Worker renderer cannot boot in the browser UI isolate"));
        }
        let css_width = width.max(1) as f32 / dpr.max(f32::EPSILON);
        let css_height = height.max(1) as f32 / dpr.max(f32::EPSILON);
        canvas.set_width(width.max(1));
        canvas.set_height(height.max(1));
        let gpu = ui_gpu::platform::BrowserSurfaceCapture::capture(canvas, css_width, css_height, dpr).prepare().await.map_err(|error| js_error("gpu-boot", &error))?;
        Ok(JsValue::from(BrowserRendererBootstrap { gpu: Some(gpu), plugins, plugin_filter, width, height, dpr, wake, atlas: None, icons: None, entries: None, shell: None, phase: 0, original_frame: Some(Box::new(semio_plugin::reactor::original_actor_context::OriginalActorGuestEntry::new())), original_receipt: semio_plugin::reactor::original_actor_context::OriginalActorFixedReceipt::empty() }))
    })
}
//#endregion 🚀️Boot

fn js_error(code: &str, detail: &str) -> JsValue {
    JsValue::from_str(&format!("{code}: {detail}"))
}

pub use semio_renderer_wgpu_host_base::declare_boot_subphase;
