//! 🔗️ The closed operation aggregate the root-link laws drive for the referenced-model leaves of this crate.
use crate::snapshot::original::EnergyModelSnapshot;
use crate::diff::original::EnergyModelDiff;
#[derive(Debug,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_value::RetireOwned)]
#[value(tag="mutation",rename_all="camelCase")]
pub(crate) enum Operation{ConnectReferencedModel(crate::ConnectReferencedModel),DisconnectReferencedModel(crate::DisconnectReferencedModel)}
macro_rules! from{($($name:ident),*)=>{$(impl From<crate::$name> for Operation{fn from(v:crate::$name)->Self{Self::$name(v)}})*}}
from!(ConnectReferencedModel,DisconnectReferencedModel);
impl protocol::Mutation<EnergyModelSnapshot> for Operation{type Diff=EnergyModelDiff;const DESCRIPTORS:&'static[protocol::MutationLeafDescriptor]=&[];fn descriptor(&self)->&'static protocol::MutationLeafDescriptor{panic!("actual authored link fixture directly calls its installed native leaf")}}
impl Operation{pub(crate) fn link(&self)->Option<&protocol::ArtifactLink>{match self{Self::ConnectReferencedModel(p)=>Some(&p.link),Self::DisconnectReferencedModel(_)=>None}}}
