//! 🧪️ A toy shared typed root over a vector of rows obeys the shared-root laws.
pub use semio_framework_value_control_contract::{OriginalEffectReply,OriginalEffectReplyComplete,RetainedAllocationEffect,RetainedWorkOutcome,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,ValueError,ValueRefusalKind};
pub use semio_framework_value_retirement::{retirement,retirement_fields_type,retirement_fields_seed,OriginalRetirementControl,OriginalRetirementCloseLoan,OriginalRetirementFailure,OriginalRetirementPoll,RetirementDemand};
pub use semio_framework_value_retained_clone as retained_clone;
pub mod __private{pub use semio_framework_value_snapshot_projection::snapshot_projection;}
use semio_framework_value_clone_source_testing as fixture;
use semio_framework_value_snapshot_projection as projection;
use semio_framework_value_testing_allocator as allocator;
use retained_clone::SharedTypedRoot;
use retirement::{arc_custody::ArcLease,RetireOwned};
use std::collections::HashMap;
use std::sync::{Arc,OnceLock};

#[path="shared-root-laws.rs"]
mod laws;
use laws::RootLaw;

type Lease<T>=ArcLease<T>;
struct Derived{index:OnceLock<HashMap<String,usize>>,count:OnceLock<usize>}
impl RetireOwned for Derived{
 type RetirementCursor=retirement_fields_type!(Option<HashMap<String,usize>>,Option<usize>);
 fn retirement_seed(self)->Self::RetirementCursor{let Self{index,count}=self;retirement_fields_seed!(index.into_inner(),count.into_inner())}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
struct Root{typed:Arc<Vec<String>>,cache:OnceLock<Arc<String>>,derived:OnceLock<Arc<Derived>>}
impl RetireOwned for Root{
 type RetirementCursor=retirement_fields_type!(Lease<Vec<String>>,Option<Lease<String>>,Option<Lease<Derived>>);
 fn retirement_seed(self)->Self::RetirementCursor{let Self{typed,cache,derived}=self;retirement_fields_seed!(ArcLease::new(typed),cache.into_inner().map(ArcLease::new),derived.into_inner().map(ArcLease::new))}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
impl SharedTypedRoot for Root{
 type Typed=Vec<String>;
 fn typed(&self)->&Vec<String>{&self.typed}
 fn typed_mut(&mut self)->Option<&mut Vec<String>>{Arc::get_mut(&mut self.typed)}
 fn from_shared_typed(typed:Arc<Vec<String>>)->Self{Self{typed,cache:OnceLock::new(),derived:OnceLock::new()}}
 fn forget_derived(&mut self){self.cache=OnceLock::new();self.derived=OnceLock::new()}
}
projection::shared_typed_root_projection!(Root);

fn law()->serde_json::Value{serde_json::from_str(include_str!("shared-root.json")).unwrap()}
fn rows()->Vec<String>{law()["rows"].as_array().unwrap().iter().map(|row|row.as_str().unwrap().to_owned()).collect()}
impl RootLaw for Root{
 fn populated()->Self{
  let root=Self::from_shared_typed(Arc::new(rows()));
  root.cache.set(Arc::new(law()["cache"].as_str().unwrap().to_owned())).unwrap();
  let derived=Derived{index:OnceLock::new(),count:OnceLock::new()};
  derived.index.set(root.typed.iter().enumerate().map(|(position,row)|(row.clone(),position)).collect()).unwrap();
  derived.count.set(root.typed.len()).unwrap();
  root.derived.set(Arc::new(derived)).ok().unwrap();
  root
 }
 fn shared(&self)->&Arc<Vec<String>>{&self.typed}
 fn caches_empty(&self)->bool{self.cache.get().is_none()&&self.derived.get().is_none()}
 fn caches_filled(&self)->bool{self.cache.get().is_some_and(|cache|cache.as_str()==law()["cache"].as_str().unwrap())&&self.derived.get().is_some_and(|derived|derived.index.get().is_some_and(|index|index.len()==rows().len())&&derived.count.get()==Some(&rows().len()))}
}

#[test]fn shared_root_seed_has_no_candidate_allocation(){let(cursor,heap)=allocator::observe_retirement_allocations(||<Root as projection::SnapshotProjection>::projection_seed());assert_eq!(heap,(0,0));std::mem::forget(cursor)}
#[test]fn shared_root_typed_access_is_unique_only(){let mut root=Root::populated();let shared=Arc::clone(&root.typed);assert!(root.typed_mut().is_none());drop(shared);root.typed_mut().unwrap().push("extra".to_owned());root.forget_derived();assert!(root.caches_empty());assert_eq!(root.typed().len(),rows().len()+1)}
#[test]fn shared_root_cancels_resident_typed_clone_on_original_source(){laws::run::<Root>(None,false)}
#[test]fn shared_root_cancels_at_each_cut_to_empty(){for cut in law()["cuts"].as_array().unwrap(){laws::run::<Root>(Some(cut.as_u64().unwrap() as usize),false)}}
#[test]fn shared_root_cancels_inside_the_typed_rows(){for cut in law()["deepCuts"].as_array().unwrap(){laws::run::<Root>(Some(cut.as_u64().unwrap() as usize),false)}}
#[test]fn shared_root_publishes_a_unique_deep_root_and_retires_it(){laws::run::<Root>(None,true)}
