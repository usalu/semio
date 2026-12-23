//! 🎟️ A retained turn intersects independent whole-owner authority before cumulative arithmetic.
use crate::{ValueError,ValueRefusalKind};
pub fn maximum(owned:usize,capacity:usize,whole:Option<usize>)->Result<usize,ValueError>{maximum_in(isize::MAX as usize,owned,capacity,whole)}
/// 🧮️ The cumulative allocation bound of one turn inside an address space of `space` bytes: the turn's capacity is an allowance, so it is cut to what the whole maximum and the address space still hold; only ownership already above them is refused.
pub fn maximum_in(space:usize,owned:usize,capacity:usize,whole:Option<usize>)->Result<usize,ValueError>{
 let bound=whole.filter(|maximum|*maximum<space);
 match bound.unwrap_or(space).checked_sub(owned){
  Some(remaining)=>Ok(owned+remaining.min(capacity)),
  None=>Err(ValueError::new(ValueRefusalKind::OwnershipLimit,match bound{Some(maximum)=>format!("native turn capacity: {owned} owned bytes already exceed the whole maximum of {maximum} bytes (turn capacity {capacity})"),None=>format!("native turn capacity: {owned} owned bytes exceed the address space of {space} bytes (turn capacity {capacity})")}))
 }
}
