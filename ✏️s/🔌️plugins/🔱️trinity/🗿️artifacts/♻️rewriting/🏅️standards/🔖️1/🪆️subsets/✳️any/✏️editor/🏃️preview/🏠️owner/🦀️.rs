//! 🏠️ The preview state one editor instance owns: the store, the running tool run it wakes and the working graph copy the
//! next request reuses while the graph does not move.

use std::sync::Arc;

use super::PreviewStore;
use semio_framework_job::StepContext;
use semio_framework_tool_run::ToolRunIdentity;
use semio_plugin::{ArtifactInstanceOperationOwner, PluginLifecycleFailure, PluginLifecycleStep, ToolRunJobPort};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;

/// 🔑️ What tells one published working graph from another without reading it.
pub type GraphIdentity = (usize, usize, usize, u64);

/// ⏯️ A run action asked of the host and not answered yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunRequest {
    Start,
    Finalize,
}

/// 🔗️ The half of the run the instance holds.
#[derive(Default)]
pub struct RunLink {
    pub port: Option<ToolRunJobPort>,
    pub job: Option<ToolRunIdentity>,
    pub requested: Option<(RunRequest, Option<(u64, u32)>)>,
    pub started: Option<u64>,
}

/// 🏠️ The instance operation owner of the rewriting editor.
#[derive(Default)]
pub struct RewritingInstanceOwner {
    pub preview: PreviewStore,
    pub link: RunLink,
    pub graph: Option<(GraphIdentity, Arc<SemioGraphSnapshot>)>,
    closed: bool,
}

impl RewritingInstanceOwner {
    /// ⏰️ Wakes the live run job, if any.
    pub fn wake(&self) {
        if let Some(port) = self.link.port.as_ref() {
            port.wake();
        }
    }
}

impl ArtifactInstanceOperationOwner for RewritingInstanceOwner {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn retirement_demands(&self, _body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(Default::default())
    }

    fn maintenance_step(&mut self, _cx: &mut StepContext<'_>, _grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    fn close_step(&mut self, _cx: &mut StepContext<'_>, _grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
        self.wake();
        self.preview = PreviewStore::default();
        self.link = RunLink::default();
        self.graph = None;
        self.closed = true;
        Ok(PluginLifecycleStep::Complete(Default::default()))
    }

    fn terminal_is_empty(&self) -> bool {
        self.closed
    }
}
