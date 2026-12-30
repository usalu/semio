//! 🌬️ Publishes one bounded original central-air change and its exact semantic inverse.
use super::{ConfigureAirSystem,native_birth::AirDesignPath};
use crate::{diff,snapshot};
use semio_framework_value::{ValueError,retained_clone::RetainedCloneRef};
use semio_s_artifact_energy_model_native_mutations::{leaf::{RowLeafPreparation,RowLeafSpec},row::RowOutcome,target::ArtifactOperationTargets};
use semio_s_artifact_energy_model_native_mutations_lifecycle::air_design::AtomicAirDesignPreparation;

impl<M:From<ConfigureAirSystem>> RowLeafSpec<ConfigureAirSystem,M> for AirDesignPath {
 type Input=ConfigureAirSystem;type Inverse=Option<ConfigureAirSystem>;type Core=AtomicAirDesignPreparation<Self>;
 const INVALID:protocol::RetainedDiagnosticSpec=protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Fatal,"mutation.invariant","The central-air design violates its model references or physical constraints.");
 const INVALID_REFERENCE:protocol::RetainedDiagnosticSpec=protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Error,"mutation.target-missing","The addressed air loop does not exist.");
 const DUPLICATE:protocol::RetainedDiagnosticSpec=protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Fatal,"mutation.duplicate-id","The central-air design or its loop has a duplicate identity.");
 const MISSING:protocol::RetainedDiagnosticSpec=protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Error,"mutation.target-missing","The design insertion position is outside the collection.");
 const UNCHANGED:protocol::RetainedDiagnosticSpec=protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Warning,"mutation.no-op","The central-air design is unchanged.");
 fn input(payload:RetainedCloneRef<'_,ConfigureAirSystem>)->RetainedCloneRef<'_,ConfigureAirSystem>{payload}
 fn key(payload:RetainedCloneRef<'_,ConfigureAirSystem>)->Option<RetainedCloneRef<'_,u32>>{Some(payload.project(0,|event|&event.air_loop_id.0))}
 fn inverse(payload:RetainedCloneRef<'_,ConfigureAirSystem>,previous:Self::Inverse)->M{previous.unwrap_or_else(||ConfigureAirSystem{air_loop_id:payload.get().air_loop_id,design:None,index:None}).into()}
 fn diagnostic_targets(payload:RetainedCloneRef<'_,ConfigureAirSystem>,_:RowOutcome)->Result<[protocol::RetainedDiagnosticTarget<'_>;1],ValueError>{Ok([protocol::RetainedDiagnosticTarget::Unsigned(payload.project(0,|event|&event.air_loop_id.0))])}
}
impl<M> protocol::RetainedMutationLeaf<snapshot::original::EnergyModelSnapshot,M> for ConfigureAirSystem
where M:protocol::Mutation<snapshot::original::EnergyModelSnapshot,Diff=diff::original::EnergyModelDiff>+From<ConfigureAirSystem>+Send+'static {
 type Preparation=RowLeafPreparation<Self,M,AirDesignPath>;
}
impl<M> protocol::MutationKind<snapshot::original::EnergyModelSnapshot,M> for ConfigureAirSystem
where M:protocol::Mutation<snapshot::original::EnergyModelSnapshot,Diff=diff::original::EnergyModelDiff>+From<ConfigureAirSystem> {
 const SEMANTICS:protocol::SemanticDescriptor=protocol::SemanticDescriptor{verb:"configure",entity:"air-system",kind:"configure-air-system",record:"ConfiguredAirSystem"};
 fn label(&self)->protocol::LocalizedLabel{protocol::LocalizedLabel::native("Configure central air system","Zentrales Lüftungssystem konfigurieren")}
 fn target(&self)->Vec<String>{vec![self.air_loop_id.0.to_string()]}
}
impl ArtifactOperationTargets for ConfigureAirSystem {
 fn len(&self)->usize{1}
 fn segment_len(&self,index:usize)->Result<usize,ValueError>{semio_s_artifact_energy_model_native_mutations::target::unsigned_len(self.air_loop_id.0,index)}
 fn read_segment(&self,index:usize,offset:usize,output:&mut[u8])->Result<usize,ValueError>{semio_s_artifact_energy_model_native_mutations::target::read_unsigned(self.air_loop_id.0,index,offset,output)}
}
