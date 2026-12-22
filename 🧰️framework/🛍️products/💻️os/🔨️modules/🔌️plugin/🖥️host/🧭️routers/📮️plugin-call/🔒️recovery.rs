//! 🔒️ Fixed process custody for exact query owners that cannot complete their original retirement.
use super::GuestRelayOwnedQueryCall;
use semio_plugin_host_guest_runtime::{CompiledHandle,GuestRuntimes};
use std::sync::{Arc,Mutex,OnceLock,atomic::{AtomicU8,Ordering}};

const CAPACITY:usize=8;
const FREE:u8=0;
const RESERVED:u8=1;
const PARKED:u8=2;

struct Slot<T>{state:AtomicU8,parked:OnceLock<Mutex<T>>}
struct Pool<T>{slots:[Slot<T>;CAPACITY]}
impl<T> Pool<T>{
 fn new()->Self{Self{slots:std::array::from_fn(|_|Slot{state:AtomicU8::new(FREE),parked:OnceLock::new()})}}
 fn reserve(&self)->Option<Permit<'_,T>>{self.slots.iter().enumerate().find_map(|(index,slot)|slot.state.compare_exchange(FREE,RESERVED,Ordering::AcqRel,Ordering::Acquire).ok().map(|_|Permit{pool:self,index,active:true}))}
 fn counts(&self)->(usize,usize){self.slots.iter().fold((0,0),|(reserved,parked),slot|match slot.state.load(Ordering::Acquire){RESERVED=>(reserved+1,parked),PARKED=>(reserved,parked+1),_=>(reserved,parked)})}
}
struct Permit<'a,T>{pool:&'a Pool<T>,index:usize,active:bool}
impl<T> Permit<'_,T>{
 fn park(mut self,value:T)->Result<(),(Self,T)>{
  let slot=&self.pool.slots[self.index];
  match slot.parked.set(Mutex::new(value)){
   Ok(())=>{slot.state.store(PARKED,Ordering::Release);self.active=false;Ok(())},
   Err(value)=>Err((self,value.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner))),
  }
 }
}
impl<T> Drop for Permit<'_,T>{fn drop(&mut self){if self.active{let result=self.pool.slots[self.index].state.compare_exchange(RESERVED,FREE,Ordering::AcqRel,Ordering::Acquire);assert!(std::thread::panicking()||result.is_ok(),"query recovery reservation changed before release")}}}

struct ParkedQuery{_call:GuestRelayOwnedQueryCall,_runtime:Arc<GuestRuntimes>,_compiled:Arc<CompiledHandle>}
static QUERY_RECOVERY:OnceLock<Pool<ParkedQuery>>=OnceLock::new();
fn query_recovery()->&'static Pool<ParkedQuery>{QUERY_RECOVERY.get_or_init(Pool::new)}

/// 🎟️ Reserves one fixed process slot before an operation can acquire native resources.
pub struct GuestRelayQueryRecoveryPermit{permit:Permit<'static,ParkedQuery>}
impl GuestRelayQueryRecoveryPermit{
 pub fn try_reserve()->Option<Self>{query_recovery().reserve().map(|permit|Self{permit})}
 /// 📦️ Consumes the permit and parks the exact Source, runtime and compiled origin without a retry loop.
 pub fn park(self,call:GuestRelayOwnedQueryCall,runtime:Arc<GuestRuntimes>,compiled:Arc<CompiledHandle>){
  if self.permit.park(ParkedQuery{_call:call,_runtime:runtime,_compiled:compiled}).is_err(){panic!("exclusive query recovery slot was already occupied")}
 }
 pub fn counts()->(usize,usize){query_recovery().counts()}
 pub fn capacity()->usize{CAPACITY}
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn reservations_are_bounded_reusable_and_parked_slots_are_not_reissued(){
  let law: serde_json::Value = serde_json::from_str(include_str!("🔒️recovery-test.json")).unwrap();
  let count = |key: &str| law[key].as_u64().unwrap() as usize;
  assert_eq!(CAPACITY, count("capacity"));
  let pool = Pool::new();
  let mut permits: Vec<_> = (0..count("admitted")).map(|_| pool.reserve().unwrap()).collect();
  assert!(pool.reserve().is_none());
  assert_eq!(pool.counts(), (count("admitted"), 0));
  for _ in 0..count("firstParked") {
      drop(permits.pop());
      assert!(pool.reserve().unwrap().park(71u64).is_ok());
  }
  assert!(pool.reserve().is_none());
  drop(permits);
  let remaining = &law["afterRelease"];
  let after_release = (remaining["reserved"].as_u64().unwrap() as usize, remaining["parked"].as_u64().unwrap() as usize);
  assert_eq!(pool.counts(), after_release);
  let permits: Vec<_> = (0..count("admittedAfterRelease")).map(|_| pool.reserve().unwrap()).collect();
  assert!(pool.reserve().is_none());
  drop(permits);
  assert_eq!(pool.counts(), after_release);
 }
 #[test]
 fn concurrent_reservations_cannot_exceed_fixed_custody(){
  let pool=Pool::new();let successes=std::thread::scope(|scope|{let handles:Vec<_>=(0..CAPACITY*2).map(|value|{let pool=&pool;scope.spawn(move||match pool.reserve(){Some(permit)=>permit.park(value).is_ok(),None=>false})}).collect();handles.into_iter().map(|handle|handle.join().unwrap()).filter(|success|*success).count()});
  assert_eq!(successes,CAPACITY);assert_eq!(pool.counts(),(0,CAPACITY));assert!(pool.reserve().is_none());
 }
}
