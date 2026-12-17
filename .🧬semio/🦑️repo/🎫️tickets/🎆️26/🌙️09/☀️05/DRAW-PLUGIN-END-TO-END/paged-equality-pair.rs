//! 🪡️ Paid indexed element-pair selection for the staged XML paged equality frontier.
use semio_framework_value::{RetainedAllocationEffect,RetainedWorkOutcome,ValueError,ValueRefusalKind};
use semio_framework_value_persistent::list::PagedList;

/// ⛽️ Bounds a single radix lookup without inspecting either original owner.
pub const fn maximum_lookup_work()->u64{4+2*((usize::BITS as u64+3)/4)}

/// 🔎️ Borrows two original elements only after both physical radix paths are funded.
pub fn paged_pair<T,R,const N:usize>(left:&PagedList<T,N>,right:&PagedList<T,N>,index:usize,effect:&mut RetainedAllocationEffect<'_>,receive:impl for<'a> FnOnce(&'a T,&'a T,&mut RetainedAllocationEffect<'_>)->Result<R,ValueError>)->RetainedWorkOutcome<Option<R>,ValueError>{
 let before=effect.performed_work();
 let result=(||{
  if effect.work_source_turn().is_none(){return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"paged equality requires its original source turn"))}
  let grant=effect.grant();if grant.maximum_items==0||grant.maximum_depth==0{return Ok(None)}
  let l=left.get_source_work_demand(index).map_err(|error|ValueError::literal(ValueRefusalKind::InvariantViolated,error.reason))?;
  let r=right.get_source_work_demand(index).map_err(|error|ValueError::literal(ValueRefusalKind::InvariantViolated,error.reason))?;
  if l>maximum_lookup_work()||r>maximum_lookup_work(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"paged lookup exceeds radix bound"))}
  let needed=l.checked_add(r).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"paged pair work overflow"))?;
  if effect.remaining_work_units()?<needed{return Ok(None)}
  if !effect.performed(needed)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"paged pair refused preflighted work"))}
  let a=left.get_source_step(index,l);let b=right.get_source_step(index,r);
  if a.work!=u128::from(l)||b.work!=u128::from(r){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"paged lookup differs from its original quote"))}
  let a=a.result.map_err(|error|ValueError::literal(ValueRefusalKind::InvariantViolated,error.reason))?.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"funded left lookup returned no item"))?;
  let b=b.result.map_err(|error|ValueError::literal(ValueRefusalKind::InvariantViolated,error.reason))?.ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"funded right lookup returned no item"))?;
  receive(a,b,effect).map(Some)
 })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}
