//! 🧻️ Staged slice of the `typed-operations` band of the mounted artifact instance: its `instance-docs` members (WP6 step S0 of the instance family).
//!
//! 🧾️ Typed operations of the mounted artifact instance: typed-operation publication, typed-command dispatch, configuration and the history panel.
use semio_plugin_ownership::bounded_ownership::ARTIFACT_LIVE_OUTPUT_SLOTS;
use semio_plugin_command::command_admission::AdmittedToolCommand;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use semio_plugin_decl_emission::Emit;
use crate::EnvelopeJobs;
use semio_framework::{Fault, FaultCode, FaultFrom, FaultOrigin};
use std::future::Future;
use store::{MemberFactory, Mutation, ReferenceSpaceMember};
use protocol::OpText;
use semio_plugin_instance_jobs::jobs_components::{PendingReserved, ToolOperations};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_job::reserved_jobs::QualifiedToolProof;
use semio_ui_contract::*;

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> EnvelopeJobs<A, M> {
    /// 🔎️ Whether any live envelope decode still has worker close or step work this turn can run.
    pub(crate) fn has_runnable_artifact_envelope_decode(&self) -> bool {
        (0..ARTIFACT_LIVE_OUTPUT_SLOTS).any(|index| self.envelope_decode_jobs.entry(index).is_some_and(|(_, active)| active.has_runnable_work()))
    }

    pub fn has_runnable_artifact_envelope_decode_worker_step(&self) -> bool {
        self.has_runnable_artifact_envelope_decode()
    }
}
