//! 👥️ The typed member store of the `model` subset of the `stdio.semio` artifact. One subset is one crate so the typed stores of the whole artifact are never instantiated in a single compilation unit; see the master plan's "Architecture > The semio artifact" section.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;

dsl::space_members! {
    native_producer:&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    history_limits: ::semio_s_artifact_stdio_semio_base::SEMIO_MEMBER_HISTORY_LIMITS,
    maximum_history_allocation_bytes: ::semio_s_artifact_stdio_semio_base::SEMIO_MEMBER_HISTORY_ALLOCATION_BYTES,
    pub enum SemioModelMember, SemioModelMemberOpen {
        Model("s.stdio.semio", "v1", "model", "stdio.semio") => (semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot, semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation, ::semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer<semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot,semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation>, ::semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer::<semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot,semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation>::new()),
    }
}

/// 🏗️ Quotes the concrete Model opener and the selected enclosing roster variant.
pub fn local_model_open_demands<O>() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
    use semio_s_artifact_stdio_semio_model::schema::{mutations::SemioModelMutation, snapshot::SemioModelSnapshot};
    let producer = semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer::<SemioModelSnapshot, SemioModelMutation>::new();
    dsl::os_store::InitialMemberStoreOpen::<SemioModelMember, SemioModelSnapshot, SemioModelMutation, _>::start_local_demands::<O>(&producer)
        .map_err(dsl::os_store::member_open::member_admission_diagnostic)
}

/// 🌿️ Opens a sealed Original Model genesis through this subset's registered catalog.
pub fn start_local_model<O>(
    admission: &mut dsl::os_store::member_open::MemberGenesisSourceAdmission<semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot>,
    output: &mut Option<O>,
    cx: &mut semio_framework_job::StepContext<'_>,
    parent: &semio_framework_job::OriginalCallerSourceParent,
    lift: impl FnOnce(SemioModelMemberOpen) -> O,
) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    dsl::os_store::InitialMemberStoreOpen::start_local(admission, output, cx, parent, semio_s_artifact_stdio_semio_base::SemioMemberStoreProducer::new(), |open| lift(SemioModelMemberOpen::Model(open)))
}
