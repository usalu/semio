//! 🏠️ The preview state one editor instance owns: the store, the running tool run it wakes and the working graph copy the
//! next request reuses while the graph does not move.

use std::sync::Arc;

use super::PreviewStore;
use semio_framework_job::StepContext;
use semio_framework_tool_run::ToolRunIdentity;
use semio_plugin::{ArtifactInstanceOperationOwner, PluginLifecycleFailure, PluginLifecycleStep, ToolRunJobPort};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;

/// 🔑️ The number of a working graph version, which grows whenever the content differs from the held one.
pub type GraphIdentity = u64;

/// ⏯️ A run action asked of the host and not answered yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunRequest {
    Start,
    Finalize,
}

/// 📮️ A run action on its way to the host, with the run it was asked for, the wanted result and how often the poll waited for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingRun {
    pub request: RunRequest,
    pub run: Option<(u64, u32)>,
    pub wanted: Option<u64>,
    pub polls: u8,
}

/// 🔗️ The half of the run the instance holds.
#[derive(Default)]
pub struct RunLink {
    pub port: Option<ToolRunJobPort>,
    pub job: Option<ToolRunIdentity>,
    pub requested: Option<PendingRun>,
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
    /// 🕸️ Holds `graph` and answers its version; equal content keeps the held copy and its version.
    pub fn hold_graph(&mut self, graph: &SemioGraphSnapshot) -> (GraphIdentity, Arc<SemioGraphSnapshot>) {
        let version = match &self.graph {
            Some((version, held)) if held.as_ref() == graph => return (*version, held.clone()),
            Some((version, _)) => version + 1,
            None => 0,
        };
        let held = Arc::new(graph.clone());
        self.graph = Some((version, held.clone()));
        (version, held)
    }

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
