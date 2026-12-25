// DRAFT, never compiled. Replaces `handle_in_window` and `handle` of ✏️editor/🎮️commands/🖼️import-frame-payload:
// the command only hands the file on; decoding, refusals and the edit belong to the run.
pub const IMPORT_TOOL_ID: &str = "import";

pub fn handle(payload: &ImportFramePayload) -> Emit<RemodelingMutation, NoConfigMutation> {
    let input = ToolRunInput { name: payload.name.clone(), index: payload.index, total: payload.total.max(1), bytes: payload.payload.clone().into_bytes() };
    Emit { tool_run_offers: vec![ToolRunOffer { tool_id: IMPORT_TOOL_ID.into(), input }], ..Emit::default() }
}
