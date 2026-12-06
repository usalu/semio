//! 🎬️ The fixture documents an empty mutation vocabulary.
use crate::{Snapshot,Diff};
use semio_os_kernel::{os_spr as protocol,os_store as store};
use semio_framework_value_derive::{ToValue,FromValue};
#[derive(semio_framework_value::RetireOwned, Clone,Debug,PartialEq,ToValue,FromValue,semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum Mutation {}
impl protocol::Mutation<Snapshot> for Mutation {
    type Diff=Diff;
    const DESCRIPTORS:&'static[protocol::MutationLeafDescriptor]=&[];
    fn descriptor(&self)->&'static protocol::MutationLeafDescriptor{match *self{}}


}

impl protocol::ColdMutation<Snapshot> for Mutation {
    type ReferenceDiff = Diff;
    fn diff(&self,_base:&Snapshot)->protocol::MutationOutcome<Diff>{match *self{}}
    fn inverse(&self,_base:&Snapshot)-> Result<Vec<Self>, semio_framework_value::ValueError> {
    Ok((|| {match *self{}
    })())
}
}
/// 🕳️ An empty vocabulary has no kinds, so no operation of it is ever labelled.
impl semio_os_kernel::SemanticMutation<Snapshot> for Mutation {
    fn kinds()->&'static[semio_os_kernel::SemanticDescriptor]{&[]}
    fn semantics(&self)->&'static semio_os_kernel::SemanticDescriptor{match *self{}}
    fn label(&self)->semio_ui_locale::LocalizedLabel{match *self{}}
    fn target(&self)->Vec<String>{match *self{}}
}
impl protocol::OpText for Mutation {
    fn parse_op(_line:&str)->Result<Self,store::TextError>{Err(store::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "fixture has no mutations",store::TextSpan::at(1,1)))}
    fn print_op(&self)->String{match *self{}}
}
impl protocol::OpBinary for Mutation {
    fn encode_op(&self)->Result<Vec<u8>,protocol::ProtocolError>{match *self{}}
    fn decode_op(_bytes:&[u8])->Result<Self,protocol::ProtocolError>{Err(protocol::ProtocolError::Malformed{what:"neutral-host-mutation",offset:0,detail:"fixture has no mutations".into()})}
}
semio_os_kernel::original_decoded_operation_receiving!(Mutation);
semio_os_kernel::artifact_persisted_encoded_binary_operation!(Mutation);
