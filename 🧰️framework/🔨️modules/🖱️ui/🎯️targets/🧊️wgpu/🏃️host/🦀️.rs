// #region host
//! 📋️ Clipboard host: the finite clipboard read and write job and the browser clipboard text calls.

#[cfg(target_os = "linux")]
#[path = "🐧️linux-read/🦀️.rs"]
pub mod linux_clipboard_read;
#[cfg(target_os = "linux")]
pub use linux_clipboard_read::focus as x11_clipboard_focus;

#[cfg(target_os = "macos")]
#[path = "📋️native-read/🦀️.rs"]
pub mod native_read;
#[cfg(target_os = "windows")]
#[path = "🪟️windows-read/🦀️.rs"]
pub mod windows_read;

#[cfg(target_os = "macos")]
type PlatformClipboardReadPort = native_read::MacClipboardReadPort;
#[cfg(target_os = "windows")]
type PlatformClipboardReadPort = windows_read::WindowsClipboardReadPort;

#[cfg(not(target_arch = "wasm32"))]
const fn native_clipboard_read_route(supported: bool, registered: bool, resident: bool) -> bool {
    supported && (registered || resident)
}

/// 📋️ Reports a registered native helper without starting or reading the clipboard.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_clipboard_read_available() -> bool {
    #[cfg(target_os = "macos")]
    let registered = native_read::clipboard_helper_available();
    #[cfg(target_os = "windows")]
    let registered = windows_read::clipboard_helper_available();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let registered = false;
    native_clipboard_read_route(cfg!(any(target_os = "macos", target_os = "windows")), registered, false)
}

//#region 🔖️ClipboardHost
#[cfg(not(target_arch = "wasm32"))]
pub enum ClipboardIoOperation {
    Read,
    Write(String),
}

#[cfg(not(target_arch = "wasm32"))]
pub enum ClipboardContent {
    Text(String),
    ImageRgba8 { width: u32, height: u32, bytes: Vec<u8> },
}

/// 📋️ Worker-owned native clipboard operation. Hosts submit it to the process `WorkerPool`
/// I/O lane and poll the returned receiver; no event callback executes or waits for `arboard`.
#[cfg(not(target_arch = "wasm32"))]
pub struct ClipboardIoJob {
    pub operation: std::mem::ManuallyDrop<Option<ClipboardIoOperation>>,
    closing: bool,
    completed: bool,
    cancelled: bool,
    fault: semio_framework_job_payload::RetainedPayloadBuilder,
    fault_cursor: usize,
    read_state: bounded_read::ClipboardReadState,
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    native_read: Option<PlatformClipboardReadPort>,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn native_read_carrier_bytes() -> usize { std::mem::size_of::<Option<PlatformClipboardReadPort>>() }
#[cfg(all(not(target_arch = "wasm32"), not(any(target_os = "macos", target_os = "windows"))))]
fn native_read_carrier_bytes() -> usize { 0 }

#[cfg(not(target_arch = "wasm32"))]
pub struct ClipboardIoJobInitializer { operation: Option<ClipboardIoOperation> }
#[cfg(not(target_arch = "wasm32"))]
impl ClipboardIoJobInitializer {
    pub fn read() -> Self { Self { operation: Some(ClipboardIoOperation::Read) } }
    pub fn write(text: String) -> Self { Self { operation: Some(ClipboardIoOperation::Write(text)) } }
    pub fn original_write_text(&self) -> Option<&String> { match self.operation.as_ref() { Some(ClipboardIoOperation::Write(text)) => Some(text), _ => None } }
}
#[cfg(not(target_arch = "wasm32"))]
unsafe impl semio_framework_job_worker_authority::WorkerJobInitializer<ClipboardIoJob> for ClipboardIoJobInitializer {
    fn initialization_demand(&self, _: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<ClipboardIoOperation>>() + 3 * std::mem::size_of::<bool>() + std::mem::size_of::<usize>() + semio_framework_job_payload::RetainedPayloadBuilder::empty_carrier_copy_bytes() + bounded_read::ClipboardReadState::empty_carrier_copy_bytes() + native_read_carrier_bytes(), depth: 1, ..Default::default() })
    }
    unsafe fn initialize_step(&mut self, target: *mut std::mem::MaybeUninit<ClipboardIoJob>, grant: semio_framework_job::RetainedCloneGrant) -> Result<semio_framework_job_worker_authority::WorkerJobInitializationStep, semio_framework_value::ValueError> {
        let demand = self.initialization_demand(grant.maximum_copy_bytes)?;
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth { return Ok(semio_framework_job_worker_authority::WorkerJobInitializationStep { progress: Default::default(), complete: false }); }
        let target = target.cast::<ClipboardIoJob>();
        unsafe { std::ptr::addr_of_mut!((*target).operation).write(std::mem::ManuallyDrop::new(self.operation.take())); std::ptr::addr_of_mut!((*target).closing).write(false); std::ptr::addr_of_mut!((*target).completed).write(false); std::ptr::addr_of_mut!((*target).cancelled).write(false); std::ptr::addr_of_mut!((*target).fault_cursor).write(0); semio_framework_job_payload::RetainedPayloadBuilder::initialize_empty_at(std::ptr::addr_of_mut!((*target).fault), semio_framework_job_payload::JobPayloadStream::Fault); bounded_read::ClipboardReadState::initialize_empty_at(std::ptr::addr_of_mut!((*target).read_state)); }
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        unsafe { std::ptr::addr_of_mut!((*target).native_read).write(None); }
        Ok(semio_framework_job_worker_authority::WorkerJobInitializationStep { progress: semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, complete: true })
    }
    fn initialization_input_is_empty(&self) -> bool { self.operation.is_none() }
    fn partial_retirement_demands(&self, _: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { Ok(semio_framework_value::RetirementDemand { release_bytes: match self.operation.as_ref() { Some(ClipboardIoOperation::Write(text)) => text.capacity(), _ => 0 }, depth: 1, ..Default::default() }) }
    unsafe fn close_partial_step(&mut self, _: *mut std::mem::MaybeUninit<ClipboardIoJob>, grant: semio_framework_job::RetainedCloneGrant) -> Result<semio_framework_value::RetainedCloneStep, semio_framework_value::ValueError> { let demand = self.partial_retirement_demands(grant.maximum_copy_bytes)?; if grant.maximum_items == 0 || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth { return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())); } drop(self.operation.take()); Ok(semio_framework_value::RetainedCloneStep::Complete(semio_framework_job::RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })) }
    fn partial_terminal_is_empty(&self) -> bool { self.operation.is_none() }
}

#[cfg(not(target_arch = "wasm32"))]
impl ClipboardIoJob {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    fn native_read_empty(&self) -> bool { self.native_read.is_none() }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    fn native_read_empty(&self) -> bool { true }

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    fn native_read_close_demand(&self) -> Result<Option<semio_framework_value::RetirementDemand>, semio_framework_value::ValueError> {
        let Some(port) = self.native_read.as_ref() else { return Ok(None) };
        if !self.read_state.port_closed() { return port.close_demand().map(Some); }
        Ok(Some(semio_framework_value::RetirementDemand { copy_bytes: native_read_carrier_bytes(), depth: 1, ..Default::default() }))
    }

    /// ♻️ Returns the borrowed platform recipient before the job releases its payload.
    pub fn close_read_port<P: BoundedClipboardReadPort>(&mut self, port: &mut P, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if !self.closing { return Ok(false); }
        self.read_state.close_port(port, cx)
    }

    pub fn original_write_text(&self) -> Option<&String> { match self.operation.as_ref() { Some(ClipboardIoOperation::Write(text)) => Some(text), _ => None } }
    pub fn read() -> Self {
        Self { operation: std::mem::ManuallyDrop::new(Some(ClipboardIoOperation::Read)), closing: false, completed:false, cancelled:false, fault:semio_framework_job_payload::RetainedPayloadBuilder::new(semio_framework_job_payload::JobPayloadStream::Fault), fault_cursor:0, read_state: bounded_read::ClipboardReadState::new(), #[cfg(any(target_os = "macos", target_os = "windows"))] native_read: None }
    }

    pub fn write(text: String) -> Self {
        Self { operation: std::mem::ManuallyDrop::new(Some(ClipboardIoOperation::Write(text))), closing: false, completed:false, cancelled:false, fault:semio_framework_job_payload::RetainedPayloadBuilder::new(semio_framework_job_payload::JobPayloadStream::Fault), fault_cursor:0, read_state: bounded_read::ClipboardReadState::new(), #[cfg(any(target_os = "macos", target_os = "windows"))] native_read: None }
    }

    /// 📥️ Decodes a successful read candidate. Write candidates and empty clipboards return
    /// `None`; cancellation/fault/yield are not terminal results and also return `None`.
    pub fn read_candidate<'a>(outcome: &semio_framework_job::JobOutcomeView<'a>) -> Option<ClipboardContentBorrow<'a>> {
        let semio_framework_job::JobOutcomeView::Complete {output:Some(output),..}=outcome else{return None};
        let (&kind, bytes) = output.page(0)?.split_first()?;
        match kind {
            1 => Some(ClipboardContentBorrow::Text(ClipboardTextPayload(output))),
            2 if output.page_count() == 1 => decode_clipboard_image_borrow(bytes),
            _ => None,
        }
    }
}

/// 🧩 Borrows a typed clipboard text stream from the worker's sealed retained outcome.
#[cfg(not(target_arch = "wasm32"))]
pub struct ClipboardTextPayload<'a>(&'a semio_framework_job_payload::RetainedJobPayload);

#[cfg(not(target_arch = "wasm32"))]
impl<'a> ClipboardTextPayload<'a> {
    pub fn len(&self) -> usize { self.0.len() - 1 }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    pub fn page(&self, index: usize) -> Option<&'a [u8]> {
        self.0.page(index).map(|page| if index == 0 { &page[1..] } else { page })
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub enum ClipboardContentBorrow<'a> {
    Text(ClipboardTextPayload<'a>),
    ImageRgba8 { width: u32, height: u32, bytes: &'a [u8] },
}

#[cfg(not(target_arch = "wasm32"))]
fn decode_clipboard_image_borrow(bytes: &[u8]) -> Option<ClipboardContentBorrow<'_>> {
    let width = u32::from_le_bytes(bytes.get(0..4)?.try_into().ok()?);
    let height = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?);
    let expected = usize::try_from(width).ok()?.checked_mul(usize::try_from(height).ok()?)?.checked_mul(4)?;
    let pixels = &bytes[8..];
    (pixels.len() == expected).then_some(ClipboardContentBorrow::ImageRgba8 { width, height, bytes: pixels })
}

#[cfg(not(target_arch = "wasm32"))]
#[path = "📋️text-copy/🦀️.rs"]
mod clipboard_text_copy;
#[cfg(not(target_arch = "wasm32"))]
#[path = "📥️bounded-read/🦀️.rs"]
mod bounded_read;
#[cfg(not(target_arch = "wasm32"))]
pub use bounded_read::{BoundedClipboardReadPort, ClipboardReadProgress, CLIPBOARD_READ_MAX_BYTES};
#[cfg(not(target_arch = "wasm32"))]
pub use clipboard_text_copy::ClipboardUtf8Page;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../../../🧪️tests/📋️clipboard-content/🦀️.rs"]
mod clipboard_content_tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "🧪️platform-route/🦀️.rs"]
mod clipboard_platform_route_tests;



#[cfg(not(target_arch = "wasm32"))]
impl ClipboardIoJob {
    /// 📥️ Advances a bounded original platform recipient without transferring its custody.
    pub fn step_with_read_port<'a, P: BoundedClipboardReadPort>(&'a mut self, port: &mut P, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_job::JobOutcomeBorrow;
        if !matches!(self.operation.as_ref(), Some(ClipboardIoOperation::Read)) { return Err(semio_framework_value::ValueError::invariant("clipboard read port requires a read operation").into()); }
        if self.cancelled || cx.is_cancelled() {
            let outcome = JobOutcomeBorrow::admit_cancelled(cx)?;
            if outcome.is_some() { self.cancelled = true; }
            return Ok(outcome);
        }
        if !self.completed && !self.read_state.advance(port, cx)? { return Ok(None); }
        self.completed = true;
        JobOutcomeBorrow::admit_complete(cx, None, self.read_state.output.published()).map_err(Into::into)
    }

    fn step_outcome<'a>(&'a mut self, cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<semio_framework_job::JobOutcomeBorrow<'a>>,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::JobOutcomeBorrow;
        let grant=cx.retained_grant();
        if grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
        if self.cancelled||cx.is_cancelled(){
            let outcome=JobOutcomeBorrow::admit_cancelled(cx)?;
            if outcome.is_some(){self.cancelled=true}
            return Ok(outcome)
        }
        if self.completed{return JobOutcomeBorrow::admit_complete(cx,None,self.read_state.output.published()).map_err(semio_framework_job::OriginalTurnFailure::from)}
        if cx.should_yield(){return JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from)}
        cx.set_stage("ClipboardIo");
        if let Some(ClipboardIoOperation::Write(text))=self.operation.as_ref(){
            let mut clipboard=arboard::Clipboard::new().map_err(|_|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"native clipboard write surface unavailable"))?;
            clipboard.set_text(text.as_str()).map_err(|_|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"native clipboard write failed"))?;
            self.completed=true;
            cx.consume_fuel(1);
            return JobOutcomeBorrow::admit_complete(cx,None,None).map_err(semio_framework_job::OriginalTurnFailure::from)
        }
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        if native_clipboard_read_route(true, native_clipboard_read_available(), self.native_read.is_some()) {
            if self.native_read.is_none() {
                let bytes = native_read_carrier_bytes();
                if grant.maximum_copy_bytes < bytes { return Ok(None); }
                cx.consume_retained(semio_framework_job::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
                cx.consume_fuel(1);
                self.native_read = Some(PlatformClipboardReadPort::default());
                return Ok(None);
            }
            if !self.read_state.advance(self.native_read.as_mut().expect("admitted native clipboard recipient"), cx)? { return Ok(None); }
            self.completed = true;
            return JobOutcomeBorrow::admit_complete(cx, None, self.read_state.output.published()).map_err(Into::into);
        }
        let diagnostic=b"native clipboard read requires original bounded platform recipient";
        if !self.fault.is_initialized(){let turn=self.fault.advance_initialization(cx);semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(None)}
        if self.fault_cursor<diagnostic.len(){let turn=self.fault.append_original(cx,diagnostic,&mut self.fault_cursor);semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(None)}
        if self.fault.published().is_none(){let turn=self.fault.seal(cx);semio_framework_job::receive_original_retained_work(cx,turn)?;return Ok(None)}
        JobOutcomeBorrow::admit_fault(cx,self.fault.published().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original clipboard diagnostic was not sealed"))?).map_err(semio_framework_job::OriginalTurnFailure::from)
    
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl semio_framework_job::InteractiveJob for ClipboardIoJob {
    fn step<'a>(&'a mut self, cx:&mut semio_framework_job::StepContext<'_>, _return_claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{
        match self.step_outcome(cx){
            Ok(outcome)=>semio_framework_job::InteractiveJobStep::Outcome(outcome),
            Err(failure)=>semio_framework_job::InteractiveJobStep::Continuation(failure),
        }
    }

    fn borrow_outcome<'a>(&'a self, descriptor:&'a semio_framework_job::JobOutcomeDescriptor)->Result<semio_framework_job::JobOutcomeView<'a>,semio_framework_value::ValueError>{
        match descriptor.kind(){
            semio_framework_job::JobOutcomeKind::Cancelled=>descriptor.cancelled(),
            semio_framework_job::JobOutcomeKind::Complete if self.completed=>descriptor.complete(None,self.read_state.output.published()),
            semio_framework_job::JobOutcomeKind::Yield=>descriptor.yielded(),
            semio_framework_job::JobOutcomeKind::Fault=>descriptor.fault(self.fault.published().ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"original clipboard fault absent"))?),
            _=>Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"clipboard descriptor does not match original outcome"))
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        use semio_framework_job::{InteractiveJobCloseStep as Close,RetainedCloneProgress as Progress,RetainedCloneStep,close_original_effect_step,close_original_retained_step};use semio_framework_value::{RetirementDemand,RetainedWorkPoll};
        if !self.closing{return Ok(Close::Blocked)}
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        if let Some(port) = self.native_read.as_mut() {
            if !self.read_state.port_closed() {
                let before = cx.retained_progress();
                let _ = self.read_state.close_port(port, cx)?;
                let after = cx.retained_progress();
                return Ok(Close::Pending { progress: Progress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes } });
            }
            let demand = RetirementDemand { copy_bytes: native_read_carrier_bytes(), depth: 1, ..Default::default() };
            return close_original_retained_step(cx, demand, |_| {
                drop(self.native_read.take());
                semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(Progress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
            });
        }
        if !self.read_state.port_closed(){return Ok(Close::Blocked)}
        if !self.read_state.empty(){let mut demand=self.read_state.output.retirement_demands()?;demand.depth=demand.depth.checked_add(1).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"clipboard output close depth overflow"))?;return close_original_effect_step(cx,demand,|effect|RetainedWorkPoll::Complete(self.read_state.output.close_step(effect)))}
        if !self.fault.terminal_is_empty(){let mut demand=self.fault.retirement_demands()?;demand.depth=demand.depth.checked_add(1).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"clipboard fault close depth overflow"))?;return close_original_effect_step(cx,demand,|effect|RetainedWorkPoll::Complete(self.fault.close_step(effect)))}
        if self.operation.is_none(){return Ok(Close::Complete{progress:Progress::default()})}
        let bytes=match self.operation.as_ref(){Some(ClipboardIoOperation::Write(text))=>text.capacity(),_=>0};let step=close_original_retained_step(cx,RetirementDemand{release_bytes:bytes,depth:1,..Default::default()},|_|{*self.operation=None;semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Progress{copied_items:1,released_bytes:bytes,..Default::default()})),work:1}})?;
        Ok(match step{Close::Pending{progress}if self.operation.is_none()=>Close::Complete{progress},step=>step})
    }

    fn next_close_copy_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{#[cfg(any(target_os="macos",target_os="windows"))] if let Some(demand)=self.native_read_close_demand()?{return Ok(demand.copy_bytes)}if !self.read_state.empty(){return Ok(self.read_state.output.retirement_demands()?.copy_bytes)}if !self.fault.terminal_is_empty(){return Ok(self.fault.retirement_demands()?.copy_bytes)}Ok(0)}
    fn next_close_capacity_byte_demand(&self,_copy:usize)->Result<usize,semio_framework_value::ValueError>{#[cfg(any(target_os="macos",target_os="windows"))] if let Some(demand)=self.native_read_close_demand()?{return Ok(demand.capacity_bytes)}if !self.read_state.empty(){return Ok(self.read_state.output.retirement_demands()?.capacity_bytes)}if !self.fault.terminal_is_empty(){return Ok(self.fault.retirement_demands()?.capacity_bytes)}Ok(0)}
    fn next_close_release_byte_demand(&self)->Result<usize,semio_framework_value::ValueError>{#[cfg(any(target_os="macos",target_os="windows"))] if let Some(demand)=self.native_read_close_demand()?{return Ok(demand.release_bytes)}if !self.read_state.empty(){return Ok(self.read_state.output.retirement_demands()?.release_bytes)}if !self.fault.terminal_is_empty(){return Ok(self.fault.retirement_demands()?.release_bytes)}Ok(match self.operation.as_ref(){Some(ClipboardIoOperation::Write(text))=>text.capacity(),_=>0})}
    fn next_close_depth_demand(&self)->Result<usize,semio_framework_value::ValueError>{#[cfg(any(target_os="macos",target_os="windows"))] if let Some(demand)=self.native_read_close_demand()?{return Ok(demand.depth)}if !self.read_state.empty(){return self.read_state.output.retirement_demands()?.depth.checked_add(1).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"clipboard output close depth overflow"))}if !self.fault.terminal_is_empty(){return self.fault.retirement_demands()?.depth.checked_add(1).ok_or_else(||semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit,"clipboard fault close depth overflow"))}Ok(usize::from(self.operation.is_some()))}
    fn terminal_is_empty(&self)->bool{self.closing&&self.operation.is_none()&&self.fault.terminal_is_empty()&&self.read_state.empty()&&self.read_state.port_closed()&&self.native_read_empty()}

}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for ClipboardIoJob{fn drop(&mut self){assert!(std::thread::panicking()||(self.operation.is_none()&&self.fault.terminal_is_empty()&&self.read_state.empty()&&self.read_state.port_closed()&&self.native_read_empty()),"original clipboard owner reached Drop before funded closure");}}

#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
pub async fn clipboard_write_text(text: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.navigator().clipboard().write_text(text);
    }
}

/** 📖️ The wasm mirror of `clipboard_read_text` above — `async` because the browser's Clipboard API
 * is Promise-based with no synchronous escape hatch; a caller drives this from a
 * owned browser-local task (see `report-w3-clipboard-dnd.md`), since the OS
 * clipboard permission prompt/read can't resolve within one synchronous per-frame call. */
#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
pub async fn clipboard_read_text() -> Option<String> {
    let promise = web_sys::window()?.navigator().clipboard().read_text();
    semio_framework_async::browser::JsFuture::from(promise).await.ok()?.as_string()
}
//#endregion 🔖️ClipboardHost
// #endregion host
