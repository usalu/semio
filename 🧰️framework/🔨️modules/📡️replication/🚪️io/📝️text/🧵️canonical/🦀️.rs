//! 🧵️ Canonical JSON projects the original semantic protocol fields only within text IO.
#[path="🔏️seal/🦀️.rs"]
mod seal;
pub use seal::{ArtifactCanonicalEditSealCursor,canonical_edit_seal_header_byte,CANONICAL_EDIT_MAXIMUM_BYTES,CANONICAL_EDIT_TOO_LARGE};
use crate::{Edit, MutationMeta, MutationOrigin, TransactionRef};
use semio_framework_pack_json::{ArtifactCanonicalJsonTree, ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText};
use semio_framework_value::{ValueError, ValueRefusalKind};

fn absent()->ValueError {ValueError::literal(ValueRefusalKind::InvariantViolated,"canonical original protocol field ordinal is absent")}
fn selected(ordinal:&mut usize,present:bool)->bool {if !present{return false;}if *ordinal==0{return true;}*ordinal-=1;false}
static OWNER_KIND:&str="owner";
static CONTRIBUTED_KIND:&str="contributed";
static TRANSACTION_KIND:&str="transaction";

impl<M:ArtifactCanonicalJsonTree> Edit<M> {
 fn canonical_field(&self,mut ordinal:usize)->Result<(&'static str,&dyn ArtifactCanonicalJsonTree),ValueError>{
  if selected(&mut ordinal,true){return Ok(("id",&self.id));}
  if selected(&mut ordinal,self.actor.is_some()){return Ok(("actor",&self.actor));}
  if selected(&mut ordinal,true){return Ok(("forwards",&self.forwards));}
  if selected(&mut ordinal,!self.mutation_meta.is_empty()){return Ok(("mutationMeta",&self.mutation_meta));}
  if selected(&mut ordinal,self.verb.is_some()){return Ok(("verb",&self.verb));}
  if selected(&mut ordinal,true){return Ok(("startedAt",&self.started_at));}
  if selected(&mut ordinal,self.finished_at.is_some()){return Ok(("finishedAt",&self.finished_at));}
  if selected(&mut ordinal,true){return Ok(("line",&self.line));}
  Err(absent())
 }
}
impl<M:ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for Edit<M> {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(1+usize::from(self.actor.is_some())+1+usize::from(!self.mutation_meta.is_empty())+usize::from(self.verb.is_some())+1+usize::from(self.finished_at.is_some())+1))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{Ok(self.canonical_field(ordinal)?.1)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{Ok(self.canonical_field(ordinal)?.0.into())}
}
/// 📦️ Borrows the full recovery wire, with the derived inverse and ledger position, from the original edit allocation while semantic seals keep their independent fields.
#[repr(transparent)]
pub struct EditWireTree<M>(Edit<M>);
impl<M:ArtifactCanonicalJsonTree> EditWireTree<M>{
    pub fn view(original:&Edit<M>)->&Self{unsafe{&*(std::ptr::from_ref(original).cast::<Self>())}}
    fn field(&self,ordinal:usize)->Result<(&'static str,&dyn ArtifactCanonicalJsonTree),ValueError>{
        let inverse=2+usize::from(self.0.actor.is_some());
        let sequence=3+usize::from(self.0.actor.is_some())+usize::from(!self.0.mutation_meta.is_empty())+usize::from(self.0.verb.is_some());
        if ordinal==inverse{return Ok(("inverse",&self.0.inverse));}
        if ordinal==sequence{return Ok(("sequenceNumber",&self.0.sequence_number));}
        self.0.canonical_field(ordinal-usize::from(ordinal>inverse)-usize::from(ordinal>sequence))
    }
}
impl<M:ArtifactCanonicalJsonTree> ArtifactCanonicalJsonTree for EditWireTree<M>{
    fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{match self.0.canonical_tree_node()?{Node::Object(count)=>Ok(Node::Object(count+2)),_=>Err(absent())}}
    fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{Ok(self.field(ordinal)?.1)}
    fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{Ok(self.field(ordinal)?.0.into())}
}

impl MutationMeta {
 fn canonical_field(&self,mut ordinal:usize)->Result<(&'static str,&dyn ArtifactCanonicalJsonTree),ValueError>{
  if selected(&mut ordinal,self.mutation_id.is_some()){return Ok(("mutation_id",&self.mutation_id));}
  if selected(&mut ordinal,!self.dependencies.is_empty()){return Ok(("dependencies",&self.dependencies));}
  if selected(&mut ordinal,true){return Ok(("base_version",&self.base_version));}
  if selected(&mut ordinal,self.author_id.is_some()){return Ok(("author_id",&self.author_id));}
  if selected(&mut ordinal,true){return Ok(("timestamp",&self.timestamp));}
  if selected(&mut ordinal,true){return Ok(("undo_policy",&self.undo_policy));}
  if selected(&mut ordinal,self.payload_hash.is_some()){return Ok(("payload_hash",&self.payload_hash));}
  if selected(&mut ordinal,self.semantic_kind.is_some()){return Ok(("semantic_kind",&self.semantic_kind));}
  if selected(&mut ordinal,self.label.is_some()){return Ok(("label",&self.label));}
  if selected(&mut ordinal,self.group_id.is_some()){return Ok(("group_id",&self.group_id));}
  if selected(&mut ordinal,!self.origin.is_owner()){return Ok(("origin",&self.origin));}
  if selected(&mut ordinal,self.transaction.is_some()){return Ok(("transaction",&self.transaction));}
  Err(absent())
 }
}
impl ArtifactCanonicalJsonTree for MutationMeta {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(usize::from(self.mutation_id.is_some())+usize::from(!self.dependencies.is_empty())+1+usize::from(self.author_id.is_some())+1+1+usize::from(self.payload_hash.is_some())+usize::from(self.semantic_kind.is_some())+usize::from(self.label.is_some())+usize::from(self.group_id.is_some())+usize::from(!self.origin.is_owner())+usize::from(self.transaction.is_some())))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{Ok(self.canonical_field(ordinal)?.1)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{Ok(self.canonical_field(ordinal)?.0.into())}
}

impl TransactionRef {
 fn canonical_field(&self,mut ordinal:usize)->Result<(&'static str,&dyn ArtifactCanonicalJsonTree),ValueError>{
  if selected(&mut ordinal,true){return Ok(("id",&self.id));}
  if selected(&mut ordinal,true){return Ok(("tool",&self.tool));}
  Err(absent())
 }
}
impl ArtifactCanonicalJsonTree for TransactionRef {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(1+1))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{Ok(self.canonical_field(ordinal)?.1)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{Ok(self.canonical_field(ordinal)?.0.into())}
}

impl MutationOrigin {
 fn canonical_field(&self,ordinal:usize)->Result<(&'static str,&dyn ArtifactCanonicalJsonTree),ValueError>{
  match(self,ordinal){
   (Self::Owner,0)=>Ok(("kind",&OWNER_KIND)),
   (Self::Contributed{..},0)=>Ok(("kind",&CONTRIBUTED_KIND)),
   (Self::Contributed{plugin_id,..},1)=>Ok(("pluginId",plugin_id)),
   (Self::Contributed{mutation_id,..},2)=>Ok(("mutationId",mutation_id)),
   (Self::Contributed{payload_hash,..},3)=>Ok(("payloadHash",payload_hash)),
   (Self::Transaction{..},0)=>Ok(("kind",&TRANSACTION_KIND)),
   (Self::Transaction{initiator},1)=>Ok(("initiator",initiator)),
   _=>Err(absent()),
  }
 }
}
impl ArtifactCanonicalJsonTree for MutationOrigin {
 fn canonical_tree_node(&self)->Result<Node<'_>,ValueError>{Ok(Node::Object(match self{Self::Owner=>1,Self::Contributed{..}=>4,Self::Transaction{..}=>2}))}
 fn canonical_tree_child(&self,ordinal:usize)->Result<&dyn ArtifactCanonicalJsonTree,ValueError>{Ok(self.canonical_field(ordinal)?.1)}
 fn canonical_tree_key(&self,ordinal:usize)->Result<ArtifactCanonicalJsonText<'_>,ValueError>{Ok(self.canonical_field(ordinal)?.0.into())}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
