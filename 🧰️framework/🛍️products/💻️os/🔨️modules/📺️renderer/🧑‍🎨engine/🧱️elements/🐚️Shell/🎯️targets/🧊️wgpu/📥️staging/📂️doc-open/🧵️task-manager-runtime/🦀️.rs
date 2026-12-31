//! 🧵️ Shell-owned Task Manager state and controls.

use super::*;
use serde_json::Value;
use std::collections::HashMap;

fn stack(direction: &str, id: &str, children: Vec<UiNode>) -> UiNode {
    UiNode::Stack(UiStackNode { direction: direction.into(), gap: None, padding: None, id: Some(id.into()), children, presence: UiPresence::default(), activate: None, drop_action: None, drop_overlay: None, menu: None })
}

fn action_button(id: String, kind: TaskManagerActionKind, label: String, action: ActionDescriptor) -> UiNode {
    UiNode::Button(UiButtonNode { id: Some(id), icon_id: kind.icon(), label: Label::data(label), action, style: None, presence: UiPresence::default(), menu: None })
}

fn task_action(kind: TaskManagerActionKind, task_id: &str) -> ActionDescriptor {
    ActionDescriptor { controller_id: TASK_MANAGER_CONTROLLER_ID.into(), action: kind.tag().into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "task": task_id }) }
}

impl OpeningState {
    /// 📈️ Replaces the actor feed: `None` is React's absent registry ("no runtime is attached"), `Some` the latest `os.runtime.metrics` snapshot.
    pub fn set_runtime_actors(&mut self, actors: Option<Vec<RuntimeActorSample>>) {
        self.runtime_actors = actors;
    }

    /// 🏃️ Replaces the runtime-owned running tasks (jobs, installations, tool calls, tool runs).
    pub fn set_runtime_tasks(&mut self, tasks: Vec<TaskManagerTask>) {
        self.runtime_tasks = tasks;
    }

    /// 🧩️ Refreshes the runtime tasks from the shell's live sources — today the plugin install in flight (`installing`, its plugin id) — keeping the start time of every task already listed so elapsed seconds survive a rebuild.
    pub fn sync_runtime_install_tasks(&mut self, installing: Option<&str>, now_ms: u64) {
        let ids: Vec<String> = installing.map(str::to_string).into_iter().collect();
        let started: HashMap<String, u64> = self.runtime_tasks.iter().map(|task| (task.id.clone(), task.started_at_ms)).collect();
        #[cfg(not(target_arch = "wasm32"))]
        let jobs: Vec<SpawnedJobRow> = {
            let plugin_of: HashMap<String, String> = semio_renderer_wgpu_host_base::observed_actors().unwrap_or_default().into_iter().map(|actor| (actor.actor_id, actor.plugin_id)).collect();
            semio_renderer_wgpu_host_base::spawned_jobs_snapshot().into_iter().map(|row| SpawnedJobRow { plugin_id: plugin_of.get(&row.job.actor_id).cloned().unwrap_or(row.job.plugin_id), key: row.job.key, kind: row.job.kind, steps: row.steps, started_at_ms: row.job.started_at_ms, cancelling: row.cancelling }).collect()
        };
        #[cfg(target_arch = "wasm32")]
        let jobs: Vec<SpawnedJobRow> = Vec::new();
        self.runtime_tasks = install_tasks(&ids, &started, now_ms).into_iter().chain(spawned_job_tasks(&jobs)).chain(tool_run_tasks(&self.tool_runs, &self.tool_run_owner, "", &started, now_ms)).collect();
    }

    /// ⏯️ Replaces the focused program's live tool runs, read from its ToolRun panel (React's `toolRunPanelTasksV1` feed). `true` when the listing changed.
    pub fn set_tool_runs(&mut self, owner: &str, runs: Vec<TaskManagerToolRun>) -> bool {
        let changed = self.tool_run_owner != owner || self.tool_runs.len() != runs.len() || self.tool_runs.iter().zip(&runs).any(|(a, b)| (&a.run, &a.label, a.completed, a.total, &a.value_text, a.paused) != (&b.run, &b.label, b.completed, b.total, &b.value_text, b.paused));
        self.tool_run_owner = owner.to_string();
        self.tool_runs = runs;
        changed
    }

    /// 💼️ Takes the queued Cancel presses of spawned plugin jobs as their ledger keys; the press reaches the job's own owner through the ledger, which only marks the row cancelling.
    pub fn take_job_cancel_requests(&mut self) -> Vec<String> {
        let (jobs, kept): (Vec<_>, Vec<_>) = core::mem::take(&mut self.runtime_requests).into_iter().partition(|request| request.kind == TaskManagerActionKind::Cancel && request.task_id.as_deref().is_some_and(|id| id.starts_with("job:")));
        self.runtime_requests = kept;
        jobs.into_iter().filter_map(|request| request.task_id?.strip_prefix("job:").map(str::to_string)).collect()
    }

    /// ⏯️ Takes the queued task presses that name a live tool run and answers each with the panel action its run offers — React's `taskManagerSuspendRef` and the run's abort: Suspend presses `pause`, Resume `resume`, Cancel `abort`. A press whose run no longer offers that control is dropped, as React drops a press on an ended run; every other task press stays queued.
    pub fn take_tool_run_control_actions(&mut self) -> Vec<ActionDescriptor> {
        let (runs, kept): (Vec<_>, Vec<_>) = core::mem::take(&mut self.runtime_requests).into_iter().partition(|request| request.task_id.as_deref().is_some_and(|id| id.starts_with("toolRun:")));
        self.runtime_requests = kept;
        runs.into_iter()
            .filter_map(|request| {
                let run = self.tool_runs.iter().find(|run| Some(task_manager_tool_run_id("", &run.run).as_str()) == request.task_id.as_deref())?;
                match request.kind {
                    TaskManagerActionKind::Suspend => run.controls.pause.clone(),
                    TaskManagerActionKind::Resume => run.controls.resume.clone(),
                    TaskManagerActionKind::Cancel => run.controls.abort.clone(),
                }
            })
            .collect()
    }

    /// 🎛️ Takes the queued Cancel presses of plugin installations — the one runtime the shell serves itself — leaving every other press queued for the runtime bridge. The result is how many install cancels were taken.
    pub fn take_install_cancel_requests(&mut self) -> usize {
        let before = self.runtime_requests.len();
        self.runtime_requests.retain(|request| !(request.kind == TaskManagerActionKind::Cancel && request.task_id.as_deref().is_some_and(|id| id.starts_with("install:"))));
        before - self.runtime_requests.len()
    }

    /// 📡️ Refreshes the actor feed from the kernel pool's published snapshot — React's `runtimeMetricsRowsV1` input; `None` while no kernel has published one.
    pub fn sync_runtime_actors(&mut self) {
        self.runtime_actors = semio_renderer_wgpu_host_base::observed_actors().map(|actors| actors.into_iter().map(|actor| RuntimeActorSample { actor_id: actor.actor_id, plugin_id: actor.plugin_id, resident: actor.resident, shard: actor.shard }).collect());
    }

    /// 🎛️ Hands every queued actor press to the kernel pool through the host-base actor observation port; task presses stay queued. The result is how many were forwarded.
    pub fn forward_actor_requests(&mut self) -> usize {
        use semio_renderer_wgpu_host_base::{ActorControl, ActorControlKind, request_actor_control};
        let (actors, kept): (Vec<_>, Vec<_>) = core::mem::take(&mut self.runtime_requests).into_iter().partition(|request| request.actor_id.is_some());
        self.runtime_requests = kept;
        let forwarded = actors.len();
        for request in actors {
            let kind = match request.kind {
                TaskManagerActionKind::Suspend => ActorControlKind::Suspend,
                TaskManagerActionKind::Resume => ActorControlKind::Resume,
                TaskManagerActionKind::Cancel => ActorControlKind::Cancel,
            };
            request_actor_control(ActorControl { kind, actor_id: request.actor_id.unwrap_or_default() });
        }
        forwarded
    }

    /// 🎛️ Queues the actor or task action a Task Manager control sent; `false` when the action is not one of React's three or names nothing.
    pub fn queue_task_manager_request(&mut self, action: &ActionDescriptor) -> bool {
        let Some(kind) = TaskManagerActionKind::from_tag(&action.action) else { return false };
        let args = action.args.as_ref().map(dsl_value_as_json);
        let field = |name: &str| args.as_ref().and_then(|args| args.get(name)).and_then(Value::as_str).map(str::to_string);
        let (actor_id, task_id) = (field("actorId"), field("task"));
        if actor_id.is_none() && task_id.is_none() {
            return false;
        }
        self.runtime_requests.push(TaskManagerRequest { kind, actor_id, task_id });
        true
    }

    /// 🎛️ Hands the queued requests to the runtime bridge, oldest first.
    pub fn take_task_manager_requests(&mut self) -> Vec<TaskManagerRequest> {
        core::mem::take(&mut self.runtime_requests)
    }

    /// 🏃️ React's `TaskManagerTaskRow` for one runtime task: title and state, lane and owner, progress bar, progress line and its Suspend/Resume/Cancel controls.
    pub fn runtime_task_nodes(&self, task: &TaskManagerTask, now_ms: u64, is_de: bool) -> Vec<UiNode> {
        let text = task_manager_progress_text(task, now_ms, is_de);
        let cancelling = task.state == TaskManagerTaskState::Cancelling;
        let suspended = task.state == TaskManagerTaskState::Suspended;
        let owner = if task.owner.is_empty() { String::new() } else { format!(" · {}", task.owner) };
        let mut children = vec![
            settings_text_row(&format!("{} · {}", task.title, task.state.label(is_de))),
            settings_text_row(&format!("{}{owner}", task.lane.label(is_de))),
            UiNode::Progress(semio_ui_declaration::ui::UiProgressNode {
                id: format!("os.task-manager.progress.{}", task.id),
                completed: task.progress.as_ref().map_or(task.steps.unwrap_or(0), |progress| progress.completed) as f64,
                total: task.progress.as_ref().and_then(|progress| progress.total).filter(|total| *total > 0).map(|total| total as f64),
                value_text: Label::data(text.clone()),
                presence: UiPresence::default(),
                menu: None,
            }),
            settings_text_row(&text),
        ];
        if task.suspendable && !cancelling {
            let kind = if suspended { TaskManagerActionKind::Resume } else { TaskManagerActionKind::Suspend };
            children.push(action_button(format!("os.task-manager.{}.{}", kind.tag(), task.id), kind, kind.task_label(is_de, &task.title), task_action(kind, &task.id)));
        }
        if !cancelling {
            let kind = TaskManagerActionKind::Cancel;
            children.push(action_button(format!("os.task-manager.cancel.{}", task.id), kind, kind.task_label(is_de, &task.title), task_action(kind, &task.id)));
        }
        vec![stack("column", &format!("os.task-manager.task.{}", task.id), children)]
    }

    /// 🧵️ React's actors section: its title above the actor `TableScene` (twelve columns, one row per actor with Suspend/Resume/Cancel) the generic Table surface paints — or the distinct `no-runtime` / `no-actors` notice.
    pub fn task_manager_actor_nodes(&self, is_de: bool) -> UiNode {
        let title = settings_text_row(shell_chrome_string("taskManager.actorsTitle", is_de));
        let Some(actors) = &self.runtime_actors else {
            return stack("column", "os.task-manager.actors", vec![title, stack("column", "os.task-manager.no-runtime", vec![settings_text_row(shell_chrome_string("taskManager.noRuntime", is_de))])]);
        };
        let rows = runtime_metrics_rows(actors);
        if rows.is_empty() {
            return stack("column", "os.task-manager.actors", vec![title, stack("column", "os.task-manager.no-actors", vec![settings_text_row(shell_chrome_string("taskManager.empty", is_de))])]);
        }
        stack("column", "os.task-manager.actors", vec![title, task_manager_table_node(&rows, is_de)])
    }
}
//#endregion Panel
