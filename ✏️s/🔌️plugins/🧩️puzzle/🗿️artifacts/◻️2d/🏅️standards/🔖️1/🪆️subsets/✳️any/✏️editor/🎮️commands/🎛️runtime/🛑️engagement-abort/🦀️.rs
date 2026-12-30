//! 🛑️ Stops the addressed utility before the shared Fill tool.

use crate::editor::puzzle2d::modes::edit::{tools::fill, windows::overview::utilities::select};
use crate::editor::puzzle2d::interaction::Puzzle2dActionCtx;
use semio_plugin::kernel::Effect;
use semio_framework_pack_json::Value;
use semio_framework_tool_run::{TOOL_RUN_ABORT_ACTION_ID, TOOL_RUN_ARG_GENERATION, TOOL_RUN_ARG_RUN_ID};

/// 🪟️ Clears one window's utility or aborts the active app-wide Fill run.
pub fn engagement_abort(ctx: &mut Puzzle2dActionCtx<'_>, _args: Option<&Value>) {
    ctx.scene.runtime.engagement_input_by_pane.insert(ctx.window_kind.to_string(), String::new());
    if ctx.view_state.and_then(|view| view.window_utility(ctx.window_id)).is_some() {
        ctx.host.borrow_mut().set_active_utility(select::UTILITY_ID);
        ctx.effects.push(Effect::SetActiveUtility { window_id: ctx.window_id.or_else(|| ctx.view_state.and_then(|view| view.window_id.as_deref())).unwrap_or(ctx.window_kind).to_string(), utility_id: String::new() });
        return;
    }
    if ctx.view_state.and_then(|view| view.active_tool_id.as_deref()) == Some(fill::TOOL_ID) {
        if let Some(run) = ctx.tool_run.map(semio_plugin::ToolRunPollView::from).filter(|run| run.tool_id == fill::TOOL_ID && !run.state.is_terminal()) {
            ctx.effects.push(Effect::DispatchAction {
                req: semio_plugin::RequestId(semio_framework_job::allocate_operation_id().0),
                action: TOOL_RUN_ABORT_ACTION_ID.into(),
                args: Some(semio_framework::dsl_value!({ TOOL_RUN_ARG_RUN_ID: run.identity.id.run.to_string(), TOOL_RUN_ARG_GENERATION: run.identity.generation })),
                delay_ms: 0,
            });
        }
        ctx.effects.push(Effect::SetActiveTool { tool_id: String::new() });
    }
}
