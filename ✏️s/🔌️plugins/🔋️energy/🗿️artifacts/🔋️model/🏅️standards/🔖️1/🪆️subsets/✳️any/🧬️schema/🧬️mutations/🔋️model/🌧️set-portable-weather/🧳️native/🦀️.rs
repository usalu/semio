//! 🧳️ The authored weather mutation publishes its two original authorities as one retained leaf.
use super::SetPortableWeather;
use crate::{diff,snapshot};
use semio_framework_value::{ValueError,retained_clone::RetainedCloneRef};
use semio_s_artifact_energy_model_native_mutations::{leaf::{RowLeafSpec,RowLeafPreparation},row::RowOutcome,target::ArtifactOperationTargets};
use semio_s_artifact_energy_model_native_mutations_single::portable_weather::{PortableWeatherPath,PortableWeatherPreparation};

/// 🌦️ The actual authored fields and their inverse remain separate optional authorities.
pub struct PortableWeatherPlan;
impl PortableWeatherPath<SetPortableWeather> for PortableWeatherPlan{
 const FIELD_WORK:u64=1;
 fn link(p:RetainedCloneRef<'_,SetPortableWeather>)->RetainedCloneRef<'_,Option<protocol::ArtifactLink>>{p.project(0,|p|&p.weather_link)}
 fn capture(p:RetainedCloneRef<'_,SetPortableWeather>)->RetainedCloneRef<'_,Option<snapshot::portable_weather::PortableWeather>>{p.project(1,|p|&p.portable_weather)}
}
impl<M:From<SetPortableWeather>> RowLeafSpec<SetPortableWeather,M,0> for PortableWeatherPlan{
 type Input=SetPortableWeather;type Inverse=(Option<protocol::ArtifactLink>,Option<snapshot::portable_weather::PortableWeather>);type Core=PortableWeatherPreparation<Self,SetPortableWeather>;
 const INVALID:protocol::RetainedDiagnosticSpec=protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Fatal,"mutation.invariant","The weather link and any retained capture must have complete identities.");
 const UNCHANGED:protocol::RetainedDiagnosticSpec=protocol::RetainedDiagnosticSpec::fixed(protocol::__diagnostic::Severity::Warning,"mutation.no-op","The weather selection and capture are already unchanged.");
 const MISSING:protocol::RetainedDiagnosticSpec=<Self as RowLeafSpec<SetPortableWeather,M,0>>::INVALID;
 fn input(p:RetainedCloneRef<'_,SetPortableWeather>)->RetainedCloneRef<'_,SetPortableWeather>{p}
 fn key(_:RetainedCloneRef<'_,SetPortableWeather>)->Option<RetainedCloneRef<'_,u32>>{None}
 fn inverse(_:RetainedCloneRef<'_,SetPortableWeather>,(weather_link,portable_weather):Self::Inverse)->M{SetPortableWeather{weather_link,portable_weather}.into()}
 fn diagnostic_targets(_:RetainedCloneRef<'_,SetPortableWeather>,_:RowOutcome)->Result<[protocol::RetainedDiagnosticTarget<'_>;0],ValueError>{Ok([])}
}
impl<M> protocol::RetainedMutationLeaf<snapshot::original::EnergyModelSnapshot,M> for SetPortableWeather
where M:protocol::Mutation<snapshot::original::EnergyModelSnapshot,Diff=diff::original::EnergyModelDiff>+From<SetPortableWeather>+Send+'static{
 type Preparation=RowLeafPreparation<Self,M,PortableWeatherPlan,0>;
}
impl<M> protocol::MutationKind<snapshot::original::EnergyModelSnapshot,M> for SetPortableWeather
where M:protocol::Mutation<snapshot::original::EnergyModelSnapshot,Diff=diff::original::EnergyModelDiff>+From<SetPortableWeather>{
 const SEMANTICS:protocol::SemanticDescriptor=protocol::SemanticDescriptor{verb:"set",entity:"portable-weather",kind:"set-portable-weather",record:"SetPortableWeather"};
 fn label(&self)->protocol::LocalizedLabel{protocol::LocalizedLabel::native("Set portable weather","Portables Wetter setzen")}
}
impl ArtifactOperationTargets for SetPortableWeather{
 fn len(&self)->usize{0}
 fn segment_len(&self,_:usize)->Result<usize,ValueError>{Err(semio_s_artifact_energy_model_native_mutations::scalar::invalid())}
 fn read_segment(&self,_:usize,_:usize,_:&mut[u8])->Result<usize,ValueError>{Err(semio_s_artifact_energy_model_native_mutations::scalar::invalid())}
}
