//! 👥️ A grouped root retires and quotes the values of its family enums in root terms, so moving leaves into families never changes a retirement receipt.
use crate::{ArtifactOwnedValueRetirementFactory,ErasedSnapshotRetirement,FactoryPayloadRetirement,FactoryProducerReply,FactoryProducerReplyComplete,OriginalRetirementFailure,OwnedValueRetirementFactory,RetainedAllocationEffect,RetireOwned,RetirementDemand,ValueError};
use crate::retirement::controlled::{controlled_retirement_birth_demand_of,ControlledRetirement};
use std::{any::{Any,TypeId},collections::HashMap,marker::PhantomData,sync::{Arc,OnceLock,RwLock}};

/// 🪢️ A grouped root wraps each family value without cloning and returns it unchanged on a pending or refused turn; the grouped `Mutations` derive implements it per family.
pub trait RetireGroup<G>:RetireOwned+From<G>{
 /// 🔙️ Extracts the family value from the root variant it was wrapped into.
 fn into_group(self)->Result<G,Self>;
}

/// 🏭️ Stateless factory over a family value that quotes exactly what the root factory quotes for the wrapped value and retires through the root's own controlled frame.
#[derive(FactoryPayloadRetirement)]
#[value(crate="crate")]
pub struct GroupRetirementFactory<R,G>(PhantomData<fn()->(R,G)>);
impl<R,G> Default for GroupRetirementFactory<R,G>{fn default()->Self{Self(PhantomData)}}
impl<R:RetireGroup<G>,G:RetireOwned> ArtifactOwnedValueRetirementFactory<G> for GroupRetirementFactory<R,G>{
 fn retirement_birth_bytes(&self,_:&G)->usize{size_of::<ControlledRetirement<R>>()}
 fn retire_owned_work_demand(&self,_:&G)->Result<u64,ValueError>{Ok(u64::from(R::controlled_retirement_supported()))}
 fn retire_owned_demands(&self,value:&G)->Result<RetirementDemand,ValueError>{controlled_retirement_birth_demand_of::<R>(value.retirement_ready())}
 fn retirement_cold_bytes(&self,value:&G)->Option<usize>{value.retirement_cold_bytes()}
 fn retirement_cold_release(&self,value:G)->Result<usize,G>{value.retirement_cold_release()}
 fn retire_owned<'reply>(&self,value:&mut Option<G>,effect:&mut RetainedAllocationEffect<'_>,reply:FactoryProducerReply<'reply,dyn ErasedSnapshotRetirement,OriginalRetirementFailure>)->FactoryProducerReplyComplete<'reply,OriginalRetirementFailure>{
  let mut staged=value.take().map(R::from);
  let complete=OwnedValueRetirementFactory::<R>::default().retire_owned(&mut staged,effect,reply);
  *value=staged.map(|row|row.into_group().unwrap_or_else(|_|unreachable!("a wrapped group value keeps its group variant")));
  complete
 }
 fn recover_retire_owned<'reply>(&self,_:&mut Option<G>,_:&mut RetainedAllocationEffect<'_>,reply:FactoryProducerReply<'reply,dyn ErasedSnapshotRetirement,OriginalRetirementFailure>)->FactoryProducerReplyComplete<'reply,OriginalRetirementFailure>{reply.pending()}
}

type Views=RwLock<HashMap<(TypeId,TypeId),&'static (dyn Any+Send+Sync)>>;

/// 🔭️ The one process-wide family factory of root `R` over family `G`; every inverse row custody holds this same allocation, so the exact-factory identity check of vector retirement stays stable across calls.
pub fn group_retirement_view<R:RetireGroup<G>,G:RetireOwned>()->&'static Arc<dyn ArtifactOwnedValueRetirementFactory<G>>{
 static VIEWS:OnceLock<Views>=OnceLock::new();
 let key=(TypeId::of::<R>(),TypeId::of::<G>());let views=VIEWS.get_or_init(Default::default);
 let found=views.read().expect("group views lock").get(&key).copied();
 let view=match found{
  Some(view)=>view,
  None=>*views.write().expect("group views lock").entry(key).or_insert_with(||{
   let leaked:&'static Arc<dyn ArtifactOwnedValueRetirementFactory<G>>=Box::leak(Box::new(Arc::new(GroupRetirementFactory::<R,G>::default())));leaked
  }),
 };
 view.downcast_ref::<Arc<dyn ArtifactOwnedValueRetirementFactory<G>>>().expect("a group view is registered under its own root and family types")
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
