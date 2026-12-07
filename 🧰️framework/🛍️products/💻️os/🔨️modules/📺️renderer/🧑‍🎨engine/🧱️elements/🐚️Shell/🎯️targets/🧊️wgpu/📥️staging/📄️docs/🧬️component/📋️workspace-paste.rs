use super::DocumentState;
use semio_framework::manifest::{CommandInvocation, CommandOwnerAddress};
use semio_framework_job::{OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{DslValue, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll};
use semio_framework_value::retained_clone::RetainedCloneClose;
use semio_renderer_wgpu_ui_engine::retained_document_consumer::UiSurfaceToken;
use semio_ui_wgpu_input::{InputState, WorkspaceClipboardToken};

#[derive(semio_framework_value::RetireOwned)]
struct WorkspacePastePayload {
    invocation: CommandInvocation,
    view: semio_framework::ViewModel,
    text: Option<String>,
    wire: Option<String>,
}

/// 📋 Holds the addressed Paste command while the originating runtime turn reads its clipboard.
pub struct WorkspacePasteRequest {
    payload: Option<WorkspacePastePayload>,
    session_instance: u32,
    surface: UiSurfaceToken,
    token: Option<WorkspaceClipboardToken>,
    received: bool,
    refusal: Option<&'static str>,
    ready: bool,
    started: bool,
    retirement: RetainedCloneClose,
}

impl WorkspacePasteRequest {
    pub fn capture(invocation: CommandInvocation, view: semio_framework::ViewModel, session_instance: u32, surface: UiSurfaceToken) -> Result<Self, (CommandInvocation, semio_framework::ViewModel)> {
        if invocation.address.command_id != "paste"
            || !matches!(invocation.address.owner, CommandOwnerAddress::App { .. })
            || invocation.arguments.contains_key("fragment")
            || invocation.arguments.contains_key("systemText")
            || invocation.arguments.get("windowId").and_then(DslValue::as_str).is_none_or(str::is_empty)
        {
            return Err((invocation, view));
        }
        Ok(Self {
            payload: Some(WorkspacePastePayload { invocation, view, text: None, wire: None }),
            session_instance,
            surface,
            token: None,
            received: false,
            refusal: None,
            ready: false,
            started: false,
            retirement: RetainedCloneClose::default(),
        })
    }

    pub fn invocation(&self) -> &CommandInvocation { &self.payload.as_ref().expect("live workspace Paste").invocation }

    pub fn window_id(&self) -> &str {
        self.invocation().arguments["windowId"].as_str().expect("captured clipboard window")
    }

    pub fn accepts_target(&self, session_instance: u32, surface: Option<UiSurfaceToken>) -> bool {
        session_instance == self.session_instance && surface == Some(self.surface)
    }

    pub fn ready(&self) -> bool { self.ready }

    pub fn started(&self) -> bool { self.started }

    pub fn start(&mut self) -> bool {
        let allowed = self.ready && !self.started && self.refusal.is_none();
        if allowed { self.started = true; }
        allowed
    }

    pub fn refusal(&self) -> Option<&'static str> { self.refusal }

    pub fn refuse(&mut self, reason: &'static str) { self.refusal.get_or_insert(reason); }

    pub fn advance<E: Clone>(&mut self, input: &mut InputState<E>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.ready { return Ok(true); }
        let metadata = std::mem::size_of::<Option<WorkspaceClipboardToken>>() + std::mem::size_of::<Option<String>>() + 2;
        let grant = cx.retained_grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < metadata || grant.maximum_depth == 0 { return Ok(false); }
        let mut leaf = grant;
        leaf.maximum_copy_bytes -= metadata;
        let progress = RetainedCloneProgress { copied_bytes: metadata, ..Default::default() };
        let Some(token) = self.token else {
            if let Some(token) = cx.with_retained_loan(leaf, |cx| input.begin_workspace_clipboard_read(cx))? {
                cx.consume_retained(progress)?;
                self.token = Some(token);
            }
            return Ok(false);
        };
        if !self.received {
            let mut result = None;
            cx.with_retained_loan(leaf, |cx| {
                result = input.take_workspace_clipboard_result(token, cx)?;
                Ok(())
            })?;
            let Some(result) = result else { return Ok(false) };
            cx.consume_retained(progress)?;
            match result {
                Ok(text) => self.payload.as_mut().expect("live workspace Paste").text = text,
                Err(_) => self.refuse("clipboard.system-read-failed"),
            }
            self.received = true;
            return Ok(false);
        }
        if !cx.with_retained_loan(leaf, |cx| input.close_workspace_clipboard_read(token, cx))? { return Ok(false); }
        cx.consume_retained(progress)?;
        self.token = None;
        self.ready = true;
        Ok(true)
    }

    /// ♻ Closes the original result slot and retires the held command after the Clipboard worker drains.
    pub fn close<E: Clone>(&mut self, input: &mut InputState<E>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(token) = self.token {
            let metadata = std::mem::size_of::<Option<WorkspaceClipboardToken>>();
            let mut leaf = cx.retained_grant();
            if leaf.maximum_copy_bytes < metadata { return Ok(false); }
            leaf.maximum_copy_bytes -= metadata;
            if !cx.with_original_retirement(|cx| cx.with_retained_loan(leaf, |cx| input.close_workspace_clipboard_read(token, cx)))? { return Ok(false); }
            cx.consume_retained(RetainedCloneProgress { copied_bytes: metadata, ..Default::default() })?;
            self.token = None;
            return Ok(false);
        }
        if self.payload.is_none() && self.retirement.is_empty() { return Ok(true); }
        cx.with_original_retirement(|cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.retirement.next_owner_demands::<WorkspacePastePayload>(self.payload.is_some(), &None, body)?;
            close_original_effect_step(cx, demand, |effect| {
                if !self.retirement.is_empty() {
                    return self.retirement.step_granted(body, effect).map_err(semio_framework_job::OriginalTurnPrimary::from);
                }
                let turn = self.retirement.begin_granted(&mut self.payload, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome {
                    result: turn.result.map_err(semio_framework_job::OriginalTurnPrimary::from)
                        .map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))),
                    work: turn.work,
                })
            })?;
            Ok(self.payload.is_none() && self.retirement.is_empty())
        })
    }

    /// 🧾 Keeps the invocation and its serialized request in the same owner across the guest call.
    pub fn prepare_wire(&mut self, docs: &DocumentState) -> Result<(&str, &semio_framework::ViewModel), &'static str> {
        let payload = self.payload.as_mut().expect("live workspace Paste");
        if !self.started || payload.wire.is_some() {
            return Err("clipboard.dispatch-state");
        }
        let text = payload.text.take().unwrap_or_default();
        payload.invocation.arguments.insert("systemText".into(), DslValue::String(text));
        docs.bind_workspace_paste(&mut payload.invocation)?;
        let wire = payload.wire.insert(semio_framework_pack_json::to_json_string(&payload.invocation));
        Ok((wire.as_str(), &payload.view))
    }
}
