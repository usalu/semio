//! 🚀️ Plain instructions run back to back on hoisted machine state; anything else stays for the single-instruction path.
use super::*;
/// 🚀️ Runs at most `limit` plain instructions of the current frame, one fuel unit each, and returns how many ran. An instruction that needs the ledger, a stack growth, or would refuse is left unexecuted with the pc on it, so the single-instruction path answers it with its exact effect or diagnostic. See <https://webassembly.github.io/spec/core/binary/instructions.html>.
pub(super) fn run(core:&mut CoreInstance,module:&CoreModule,limit:u64)->u64{
 let CoreInstance{machine,memories,globals,..}=core;
 let Some(Machine{values,frames,..})=machine.as_mut()else{return 0};
 let Some(Frame{function,pc:frame_pc,locals,..})=frames.last_mut()else{return 0};
 let Some(FunctionDecl::Defined{body,..})=module.functions.get(*function as usize)else{return 0};
 let body=&body[..];let mut pc=*frame_pc;let mut count=0;
 macro_rules! push{($value:expr)=>{{if values.len()==values.capacity(){break}values.push($value)}}}
 while count<limit{
  let Some(&opcode)=body.get(pc)else{break};let next=pc+1;
  pc=match opcode{
   0x01=>next,
   0x1a=>{if values.pop().is_none(){break}next},
   0x20=>{let Some((index,after))=leb(body,next)else{break};let Some(&value)=locals.get(index)else{break};push!(value);after},
   0x21|0x22=>{let Some((index,after))=leb(body,next)else{break};let Some(&value)=values.last()else{break};let Some(target)=locals.get_mut(index)else{break};if target.value_type()!=value.value_type(){break}*target=value;if opcode==0x21{values.pop();}after},
   0x23=>{let Some((index,after))=leb(body,next)else{break};let Some(global)=globals.get(index)else{break};push!(global.value);after},
   0x24=>{let Some((index,after))=leb(body,next)else{break};let Some(&value)=values.last()else{break};let Some(global)=globals.get_mut(index)else{break};if !global.mutable||global.value.value_type()!=value.value_type(){break}global.value=value;values.pop();after},
   0x28..=0x3e=>{let Some((alignment,mut after))=leb(body,next)else{break};if alignment>=64{break}let Ok(offset)=unsigned64(body,&mut after)else{break};let Some(memory)=memories.first_mut()else{break};if !memory_access(memory,values,opcode,offset){break}after},
   0x3f=>{let Some((index,after))=leb(body,next)else{break};let Some(memory)=memories.get(index)else{break};let pages=memory.bytes.len()/WASM_PAGE_BYTES;push!(if memory.memory64{Value::I64(pages as i64)}else{Value::I32(pages as i32)});after},
   0x41|0x42=>{let width=if opcode==0x41{32}else{64};let byte=*body.get(next).unwrap_or(&0x80);let(value,after)=if byte<0x80{(i64::from(byte)-if byte&0x40!=0{128}else{0},next+1)}else{let mut after=next;let Ok(value)=signed(body,&mut after,width)else{break};(value,after)};push!(if opcode==0x41{Value::I32(value as i32)}else{Value::I64(value)});after},
   0x43=>{let mut after=next;let Ok(bytes)=fixed::<4>(body,&mut after)else{break};push!(Value::F32(u32::from_le_bytes(bytes)));after},
   0x44=>{let mut after=next;let Ok(bytes)=fixed::<8>(body,&mut after)else{break};push!(Value::F64(u64::from_le_bytes(bytes)));after},
   0x45..=0xc4=>{if !numeric(opcode,values){break}next},
   _=>break,
  };
  count+=1;
 }
 *frame_pc=pc;count
}
#[inline(always)]
fn leb(body:&[u8],at:usize)->Option<(usize,usize)>{let byte=*body.get(at)?;if byte<0x80{return Some((usize::from(byte),at+1))}let mut after=at;let value=unsigned(body,&mut after).ok()?;Some((value,after))}
/// 💾️ Loads or stores in place when the access lies inside the retained extent and the operands have their declared types.
#[inline(always)]
fn memory_access(memory:&mut MemoryState,values:&mut Vec<Value>,opcode:u8,offset:u64)->bool{
 let store=opcode>=0x36;let Some(position)=values.len().checked_sub(if store{2}else{1})else{return false};
 let base=match(values[position],memory.memory64){(Value::I32(value),false)=>u64::from(value as u32),(Value::I64(value),true)=>value as u64,_=>return false};
 let width=match opcode{0x28|0x2a|0x34|0x35|0x36|0x38|0x3e=>4,0x29|0x2b|0x37|0x39=>8,0x2c|0x2d|0x30|0x31|0x3a|0x3c=>1,_=>2};
 let Some(address)=base.checked_add(offset).and_then(|value|usize::try_from(value).ok())else{return false};
 if address.checked_add(width).is_none_or(|end|end>memory.bytes.len()){return false}
 if store{let expected=match opcode{0x36|0x3a|0x3b=>ValueType::I32,0x38=>ValueType::F32,0x39=>ValueType::F64,_=>ValueType::I64};if values[values.len()-1].value_type()!=expected{return false}}
 admit_memory_instruction(memory,values,opcode,address,width);true
}
/// 🧮️ Folds the top operands of a numeric instruction, answering false whenever the shared evaluator would refuse.
#[inline(always)]
fn numeric(opcode:u8,values:&mut Vec<Value>)->bool{
 let length=values.len();
 if opcode==0x45{let Some(Value::I32(value))=values.last_mut()else{return false};*value=i32::from(*value==0);return true}
 if matches!(opcode,0x46..=0x4f|0x6a..=0x6c|0x71..=0x78){
  if length<2{return false}
  let(Value::I32(left),Value::I32(right))=(values[length-2],values[length-1])else{return false};
  let(l,r)=(left as u32,right as u32);
  let result=match opcode{
   0x46=>i32::from(left==right),0x47=>i32::from(left!=right),0x48=>i32::from(left<right),0x49=>i32::from(l<r),0x4a=>i32::from(left>right),0x4b=>i32::from(l>r),0x4c=>i32::from(left<=right),0x4d=>i32::from(l<=r),0x4e=>i32::from(left>=right),0x4f=>i32::from(l>=r),
   0x6a=>left.wrapping_add(right),0x6b=>left.wrapping_sub(right),0x6c=>left.wrapping_mul(right),0x71=>left&right,0x72=>left|right,0x73=>left^right,
   0x74=>left.wrapping_shl(r&31),0x75=>left.wrapping_shr(r&31),0x76=>l.wrapping_shr(r&31) as i32,0x77=>left.rotate_left(r&31),_=>left.rotate_right(r&31),
  };
  values.pop();values[length-2]=Value::I32(result);return true
 }
 let Ok(count)=numeric_arity(opcode)else{return false};let Some(start)=length.checked_sub(count)else{return false};
 let Ok(value)=execute_numeric_fixed(opcode,&values[start..])else{return false};
 values.truncate(start);values.push(value);true
}
