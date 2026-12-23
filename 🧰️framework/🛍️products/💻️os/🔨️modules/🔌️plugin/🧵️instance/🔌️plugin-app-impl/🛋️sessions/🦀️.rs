//! 🛋️ The `sessions` state part: what is open beside the document in this instance — the past-edit session and the tool
//! runs — so an agent can see where each stands and what it may do next. Read only; see [`super`].

use super::*;
use semio_framework_time_travel::TimeTravelStage;
use semio_framework_tool_run::ToolRunState;

/// 📏️ The most tool runs and replay outcomes one answer lists.
const LISTED: usize = 16;

fn quoted<T: semio_framework_value::ToValue>(value: &T) -> String {
    semio_framework_pack_json::to_json_string(value)
}

fn names(names: &[&str]) -> String {
    format!("[{}]", names.iter().map(|name| format!("\"{name}\"")).collect::<Vec<_>>().join(","))
}

/// ⏭️ The tool run verbs `state` takes.
fn tool_run_verbs(state: ToolRunState) -> &'static [&'static str] {
    match state {
        ToolRunState::Starting | ToolRunState::Running => &["toolRunPause", "toolRunAbort"],
        ToolRunState::Paused => &["toolRunResume", "toolRunStep", "toolRunAbort"],
        ToolRunState::Complete => &["toolRunFinalize", "toolRunAbort"],
        ToolRunState::Finalized | ToolRunState::Aborted | ToolRunState::Faulted => &["toolRunDismiss"],
        ToolRunState::Finalizing | ToolRunState::Aborting => &[],
    }
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + Send + 'static> VcsArtifactApp<A, M> {
    fn history_edit_part(&self) -> String {
        let session = &self.time_travel.session;
        if session.stage == TimeTravelStage::Inactive {
            return "null".to_string();
        }
        let mut verbs = vec!["historyEditExit"];
        match session.stage {
            TimeTravelStage::Editing => {
                verbs.extend(["historyEditInput", "historyEditUseSelection", "historyEditWithdraw", "historyEditDiscard"]);
                if session.accept_refusal().is_none() {
                    verbs.push("historyEditAccept");
                }
            }
            TimeTravelStage::Replaying => verbs.push("historyEditCancelReplay"),
            TimeTravelStage::Reviewing => {
                verbs.extend(["historyEditBegin", "historyEditRestore"]);
                if session.finalize_refusal().is_none() {
                    verbs.push("historyEditFinalize");
                }
                if session.rerun_refusal().is_none() {
                    verbs.push("historyEditRerun");
                }
            }
            TimeTravelStage::Choosing => verbs.extend(["historyEditCommit", "historyEditBack"]),
            TimeTravelStage::Finalizing | TimeTravelStage::Inactive => {}
        }
        let draft = self.time_travel.editor().map_or_else(
            || "null".to_string(),
            |editor| {
                let refused = editor.refused.as_ref().map_or_else(|| "null".to_string(), |(code, message)| format!("{{\"code\":{},\"message\":{}}}", quoted(code), quoted(message)));
                format!("{{\"mutationId\":{},\"position\":{},\"schema\":{},\"value\":{},\"problems\":{},\"refused\":{refused}}}", quoted(&editor.target.0), editor.position, editor.schema.map_or_else(|| "null".to_string(), |schema| quoted(&schema.to_string())), quoted(&editor.value), quoted(&editor.outcome))
            },
        );
        let outcomes = session.report.as_ref().map_or_else(|| "[]".to_string(), |report| format!("[{}]", report.outcomes.iter().filter(|outcome| outcome.worst.is_some()).take(LISTED).map(quoted).collect::<Vec<_>>().join(",")));
        let progress = session.progress.map_or_else(|| "null".to_string(), |progress| format!("{{\"done\":{},\"total\":{}}}", progress.done, progress.total));
        format!(
            "{{\"stage\":\"{}\",\"generation\":{},\"draft\":{draft},\"accepted\":{},\"review\":{},\"canFinalize\":{},\"canCommit\":{},\"finalizeRefusal\":{},\"progress\":{progress},\"outcomes\":{outcomes},\"fault\":{},\"next\":{}}}",
            session.stage.as_str(),
            session.generation,
            session.accepted.len(),
            session.review().map_or_else(|| "null".to_string(), |review| format!("\"{}\"", review.as_str())),
            session.finalize_refusal().is_none(),
            session.stage == TimeTravelStage::Choosing,
            session.finalize_refusal().map_or_else(|| "null".to_string(), |refusal| format!("\"{}\"", refusal.code())),
            quoted(&session.fault),
            names(&verbs),
        )
    }

    pub(super) fn sessions_part(&self) -> String {
        let runs = self
            .tool_runs
            .views()
            .iter()
            .take(LISTED)
            .map(|run| {
                format!(
                    "{{\"run\":{},\"toolId\":{},\"generation\":{},\"status\":{},\"stage\":{},\"completed\":{},\"total\":{},\"conflicts\":{},\"next\":{}}}",
                    run.identity.id.run,
                    quoted(&run.tool_id),
                    run.identity.generation,
                    quoted(&run.state),
                    run.progress.stage,
                    run.progress.completed,
                    quoted(&run.progress.total),
                    run.progress.conflicts,
                    names(tool_run_verbs(run.state)),
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!("{{\"historyEdit\":{},\"toolRuns\":[{runs}]}}", self.history_edit_part())
    }
}
