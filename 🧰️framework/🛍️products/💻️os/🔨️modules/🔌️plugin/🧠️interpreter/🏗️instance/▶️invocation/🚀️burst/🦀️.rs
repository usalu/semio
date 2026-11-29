//! 🚀️ Plain and structured instructions run back to back on hoisted machine state; anything else stays for the single-instruction path.
use super::*;
#[path="🧭️control/🦀️.rs"]
mod control;
/// 🚀️ Why a burst of one frame ended.
enum Exit{Stop,Call(u32,usize,bool),Returned}
/// 🚀️ Runs at most `used_limit` instructions and `fuel_limit` fuel units over the current and the frames it calls and returns to, and returns `(instructions, fuel)`. An instruction that needs the ledger, a stack growth, a paid retirement the pool cannot recycle, or would refuse is left unexecuted with the pc on it, so the single-instruction path answers it with its exact effect or diagnostic. Structured control and calls charge exactly the units the single-instruction path posts. See <https://webassembly.github.io/spec/core/binary/instructions.html>.
pub(super) fn run(core:&mut CoreInstance,module:&CoreModule,used_limit:u64,fuel_limit:u64)->(u64,u64){
 let CoreInstance{machine,memories,globals,pool,tables,..}=core;
 let Some(Machine{values,frames,..})=machine.as_mut()else{return(0,0)};
 let(mut used,mut fuel)=(0u64,0u64);
 'frames:loop{
  let depth=frames.len();
  let Some(frame)=frames.last_mut()else{break};
  let Some(FunctionDecl::Defined{body,controls:table,..})=module.functions.get(frame.function as usize)else{break};
  let body=&body[..];let mut pc=frame.pc;let mut exit=Exit::Stop;
  macro_rules! push{($value:expr)=>{{if values.len()==values.capacity(){break}values.push($value)}}}
  loop{
   if used>=used_limit||fuel>=fuel_limit{break}
   let Some(&opcode)=body.get(pc)else{break};let next=pc+1;let mut cost=1u64;
   pc=match opcode{
    0x01=>next,
    0x02..=0x04=>{let Some(after)=control::open(frame,values,pool,table,body,&module.types,opcode,pc)else{break};after},
    0x05|0x0b=>{
     let Some(index)=frame.controls.len().checked_sub(1)else{break};if opcode==0x05&&frame.controls[index].kind!=ControlKind::If{break}
     let Some((moved,spent))=control::transfer(frame,values,pool,index,false,false,true,depth>=2,fuel_limit-fuel)else{break};
     match moved{control::Moved::At(after)=>{cost=spent;after},control::Moved::Returned=>{used+=1;fuel+=spent;exit=Exit::Returned;break}}
    },
    0x0c|0x0d=>{
     let Some((depth_index,after))=leb(body,next)else{break};let conditional=opcode==0x0d;
     if conditional{let Some(Value::I32(condition))=values.last().copied()else{break};if condition==0{values.pop();pc=after;used+=1;fuel+=1;continue}}
     let Some(index)=frame.controls.len().checked_sub(depth_index.saturating_add(1))else{break};
     let Some((moved,spent))=control::transfer(frame,values,pool,index,true,conditional,true,depth>=2,fuel_limit-fuel)else{break};
     match moved{control::Moved::At(after)=>{cost=spent;after},control::Moved::Returned=>{used+=1;fuel+=spent;exit=Exit::Returned;break}}
    },
    0x0e=>{
     let Some((count,mut after))=leb(body,next)else{break};let Some(Value::I32(selector))=values.last().copied()else{break};let selector=selector as u32 as usize;
     let entries=u64::try_from(count).unwrap_or(u64::MAX).saturating_add(1);let extra=entries.saturating_add(1);if extra>=fuel_limit-fuel{break}
     let mut chosen=usize::MAX;let mut valid=true;for entry in 0..=count{let Some((value,end))=leb(body,after)else{valid=false;break};after=end;if entry==selector||entry==count&&selector>=count{chosen=value}}if !valid{break}
     let Some(index)=frame.controls.len().checked_sub(chosen.saturating_add(1))else{break};
     let Some((moved,spent))=control::transfer(frame,values,pool,index,true,true,false,depth>=2,fuel_limit-fuel-extra)else{break};
     match moved{control::Moved::At(target)=>{cost=spent+extra;target},control::Moved::Returned=>{used+=1;fuel+=spent+extra;exit=Exit::Returned;break}}
    },
    0x0f=>{
     let Some((moved,spent))=control::transfer(frame,values,pool,0,false,false,true,depth>=2,fuel_limit-fuel)else{break};
     match moved{control::Moved::At(after)=>{cost=spent;after},control::Moved::Returned=>{used+=1;fuel+=spent;exit=Exit::Returned;break}}
    },
    0x10=>{let Some((function,after))=leb(body,next)else{break};let Ok(function)=u32::try_from(function)else{break};exit=Exit::Call(function,after,false);break},
    0x11=>{
     let Some((expected,at))=leb(body,next)else{break};let Some((table,after))=leb(body,at)else{break};let Some(Value::I32(selector))=values.last().copied()else{break};
     let Some(table)=tables.get(table).filter(|table|table.element==ValueType::FuncRef)else{break};let Some(function)=table.values.get(selector as u32 as usize).copied().flatten().and_then(|value|u32::try_from(value).ok())else{break};
     let Some(expected)=module.types.get(expected)else{break};let Some(actual)=module.functions.get(function as usize).and_then(|function|module.types.get(function.type_index() as usize))else{break};if expected!=actual{break}
     exit=Exit::Call(function,after,true);break
    },
    0x1a=>{if values.pop().is_none(){break}next},
    0x1b|0x1c=>{
     let mut after=next;let declared=if opcode==0x1c{let Some((one,end))=leb(body,next)else{break};let Some(&byte)=body.get(end)else{break};if one!=1{break}after=end+1;Some(match byte{0x7f=>ValueType::I32,0x7e=>ValueType::I64,0x7d=>ValueType::F32,0x7c=>ValueType::F64,0x70=>ValueType::FuncRef,0x6f=>ValueType::ExternRef,_=>break})}else{None};
     let Some(start)=values.len().checked_sub(3)else{break};let(left,right,Value::I32(condition))=(values[start],values[start+1],values[start+2])else{break};
     if left.value_type()!=right.value_type()||declared.is_some_and(|ty|ty!=left.value_type()){break}
     values.truncate(start);values.push(if condition!=0{left}else{right});after
    },
    0x20=>{let Some((index,after))=leb(body,next)else{break};let Some(&value)=frame.locals.get(index)else{break};push!(value);after},
    0x21|0x22=>{let Some((index,after))=leb(body,next)else{break};let Some(&value)=values.last()else{break};let Some(target)=frame.locals.get_mut(index)else{break};if target.value_type()!=value.value_type(){break}*target=value;if opcode==0x21{values.pop();}after},
    0x23=>{let Some((index,after))=leb(body,next)else{break};let Some(global)=globals.get(index)else{break};push!(global.value);after},
    0x24=>{let Some((index,after))=leb(body,next)else{break};let Some(&value)=values.last()else{break};let Some(global)=globals.get_mut(index)else{break};if !global.mutable||global.value.value_type()!=value.value_type(){break}global.value=value;values.pop();after},
    0x28..=0x3e=>{let Some((alignment,mut after))=leb(body,next)else{break};if alignment>=64{break}let Ok(offset)=unsigned64(body,&mut after)else{break};let Some(memory)=memories.first_mut()else{break};if !memory_access(memory,values,opcode,offset){break}after},
    0x3f=>{let Some((index,after))=leb(body,next)else{break};let Some(memory)=memories.get(index)else{break};let pages=memory.bytes.len()/WASM_PAGE_BYTES;push!(if memory.memory64{Value::I64(pages as i64)}else{Value::I32(pages as i32)});after},
    0xfc=>{
     let Some((operation,after))=leb(body,next)else{break};
     match operation{
      0..=7=>{let Some(value)=values.last_mut()else{break};*value=match(operation,*value){(0|1,Value::F32(bits))=>Value::I32(saturating_i32_from_f32(f32::from_bits(bits),operation==0)),(2|3,Value::F64(bits))=>Value::I32(saturating_i32_from_f64(f64::from_bits(bits),operation==2)),(4|5,Value::F32(bits))=>Value::I64(saturating_i64_from_f32(f32::from_bits(bits),operation==4)),(6|7,Value::F64(bits))=>Value::I64(saturating_i64_from_f64(f64::from_bits(bits),operation==6)),_=>break};after},
      10|11=>{
       let Some(after)=(if operation==10{leb(body,after).and_then(|(destination,at)|leb(body,at).filter(|(source,_)|destination==0&&*source==0).map(|(_,end)|end))}else{leb(body,after).filter(|(memory,_)|*memory==0).map(|(_,end)|end)})else{break};
       let Some(start)=values.len().checked_sub(3)else{break};let(Value::I32(first),Value::I32(second),Value::I32(count))=(values[start],values[start+1],values[start+2])else{break};
       let(first,second,count)=(first as u32 as usize,second as u32 as usize,count as u32 as usize);
       let Some(memory)=memories.first_mut()else{break};let extent=memory.bytes.len();
       if count>WORK_CHUNK_BYTES||first.checked_add(count).is_none_or(|end|end>extent)||(operation==10&&second.checked_add(count).is_none_or(|end|end>extent)){break}
       let spent=2+if count>0{work_units(count)}else{0};if spent>fuel_limit-fuel{break}
       if operation==10{memory.bytes.copy_within(second..second+count,first)}else{memory.bytes[first..first+count].fill(second as u8)}
       values.truncate(start);cost=spent;after
      },
      _=>break,
     }
    },
    0x41|0x42=>{let width=if opcode==0x41{32}else{64};let byte=*body.get(next).unwrap_or(&0x80);let(value,after)=if byte<0x80{(i64::from(byte)-if byte&0x40!=0{128}else{0},next+1)}else{let mut after=next;let Ok(value)=signed(body,&mut after,width)else{break};(value,after)};push!(if opcode==0x41{Value::I32(value as i32)}else{Value::I64(value)});after},
    0x43=>{let mut after=next;let Ok(bytes)=fixed::<4>(body,&mut after)else{break};push!(Value::F32(u32::from_le_bytes(bytes)));after},
    0x44=>{let mut after=next;let Ok(bytes)=fixed::<8>(body,&mut after)else{break};push!(Value::F64(u64::from_le_bytes(bytes)));after},
    0x45..=0xc4=>{if !numeric(opcode,values){break}next},
    _=>break,
   };
   used+=1;fuel+=cost;
  }
  if matches!(exit,Exit::Returned){control::close(frames,pool);continue}
  frame.pc=pc;
  match exit{
   Exit::Call(function,after,indirect)=>{let Some(spent)=control::call(module,function,indirect,values,frames,pool,after,fuel_limit-fuel)else{break};used+=1;fuel+=spent},
   _=>break,
  }
 }
 (used,fuel)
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
 if matches!(opcode,0x50|0x67..=0x69|0x79..=0x7b|0xa7|0xac|0xad){
  let Some(top)=values.last_mut()else{return false};
  *top=match(opcode,*top){
   (0x50,Value::I64(value))=>Value::I32(i32::from(value==0)),
   (0x67,Value::I32(value))=>Value::I32(value.leading_zeros() as i32),(0x68,Value::I32(value))=>Value::I32(value.trailing_zeros() as i32),(0x69,Value::I32(value))=>Value::I32(value.count_ones() as i32),
   (0x79,Value::I64(value))=>Value::I64(i64::from(value.leading_zeros())),(0x7a,Value::I64(value))=>Value::I64(i64::from(value.trailing_zeros())),(0x7b,Value::I64(value))=>Value::I64(i64::from(value.count_ones())),
   (0xa7,Value::I64(value))=>Value::I32(value as i32),(0xac,Value::I32(value))=>Value::I64(i64::from(value)),(0xad,Value::I32(value))=>Value::I64(i64::from(value as u32)),
   _=>return false,
  };
  return true
 }
 if matches!(opcode,0x51..=0x5a|0x7c..=0x7e|0x83..=0x8a){
  if length<2{return false}
  let(Value::I64(left),Value::I64(right))=(values[length-2],values[length-1])else{return false};
  let(l,r)=(left as u64,right as u64);
  let result=match opcode{
   0x51..=0x5a=>{values.pop();values[length-2]=Value::I32(i32::from(match opcode{0x51=>left==right,0x52=>left!=right,0x53=>left<right,0x54=>l<r,0x55=>left>right,0x56=>l>r,0x57=>left<=right,0x58=>l<=r,0x59=>left>=right,_=>l>=r}));return true},
   0x7c=>left.wrapping_add(right),0x7d=>left.wrapping_sub(right),0x7e=>left.wrapping_mul(right),0x83=>left&right,0x84=>left|right,0x85=>left^right,
   0x86=>left.wrapping_shl((r&63) as u32),0x87=>left.wrapping_shr((r&63) as u32),0x88=>l.wrapping_shr((r&63) as u32) as i64,0x89=>left.rotate_left((r&63) as u32),_=>left.rotate_right((r&63) as u32),
  };
  values.pop();values[length-2]=Value::I64(result);return true
 }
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
