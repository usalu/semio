//! 🧭️ Structured control, calls and returns of the burst: each runs only when its whole paid sequence is the pure work units of the single-instruction path, and otherwise stays unexecuted.
use super::*;
/// 🧭️ Where a transfer lands.
pub(super) enum Moved{At(usize),Returned}
fn matches_types(values:&[Value],types:&[ValueType])->bool{values.len()==types.len()&&values.iter().zip(types).all(|(value,ty)|value.value_type()==*ty)}
/// ♻️ Whether every pooled vector of these labels can be recycled for one work unit, in order, without a paid pool growth or release.
fn recyclable(pool:&FramePool,labels:&[ControlFrame])->bool{
 let mut counts=[0usize;POOL_CLASSES];
 for label in labels{for capacity in [label.branch_types.capacity(),label.result_types.capacity()]{if let Some(class)=floor_class(capacity){counts[class]+=1}}}
 counts.iter().zip(&pool.types).all(|(&count,stack)|count==0||stack.len()+count-1<POOL_LIMIT.min(stack.capacity()))
}
/// 🧭️ Opens a block, loop or if whose label births nothing; the pc after the instruction, or none when the single-instruction path must pay or refuse it.
pub(super) fn open(frame:&mut Frame,values:&mut Vec<Value>,pool:&mut FramePool,table:&ControlTable,body:&[u8],types:&[FunctionType],opcode:u8,at:usize)->Option<usize>{
 let mut pc=at+1;let first=*body.get(pc)?;let single;
 let(parameters,results):(&[ValueType],&[ValueType])=if first==0x40{pc+=1;(&[],&[])}else if matches!(first,0x7f|0x7e|0x7d|0x7c|0x70|0x6f){pc+=1;single=[match first{0x7f=>ValueType::I32,0x7e=>ValueType::I64,0x7d=>ValueType::F32,0x7c=>ValueType::F64,0x70=>ValueType::FuncRef,_=>ValueType::ExternRef}];(&[],&single)}else{let(index,end)=leb(body,pc)?;pc=end;let signature=types.get(index)?;(&signature.parameters,&signature.results)};
 let conditional=opcode==0x04;
 let condition=if conditional{match values.last()?{Value::I32(value)=>*value!=0,_=>return None}}else{true};
 let available=values.len().checked_sub(usize::from(conditional))?;let height=available.checked_sub(parameters.len())?;
 if !matches_types(&values[height..available],parameters){return None}
 let bounds=*table.get(&at)?;
 if !condition&&bounds.else_pc.is_none(){if !matches_types(&values[height..available],results){return None}values.truncate(available);return Some(bounds.end_pc+1)}
 let kind=match opcode{0x02=>ControlKind::Block,0x03=>ControlKind::Loop,_=>ControlKind::If};
 let branch=if kind==ControlKind::Loop{parameters}else{results};
 if frame.controls.len()==frame.controls.capacity(){return None}
 let branch_pooled=pooled(&pool.types,branch.len(),None);let result_pooled=pooled(&pool.types,results.len(),branch_pooled);
 if born::<ValueType>(branch.len(),branch_pooled).ok()?+born::<ValueType>(results.len(),result_pooled).ok()?!=0{return None}
 let mut branch_types=lend(&mut pool.types,branch.len(),branch_pooled);branch_types.extend_from_slice(branch);
 let mut result_types=lend(&mut pool.types,results.len(),result_pooled);result_types.extend_from_slice(results);
 if conditional{values.pop();}
 frame.controls.push(ControlFrame{kind,start_pc:pc,end_pc:bounds.end_pc,stack_height:height,branch_types,result_types});
 Some(if condition{pc}else{bounds.else_pc?+1})
}
/// 🧭️ Retires labels down to the target and moves its values exactly as the paid plan does, answering the fuel units that plan posts. `quick` allows the one-unit shortcut of the single-instruction path.
pub(super) fn transfer(frame:&mut Frame,values:&mut Vec<Value>,pool:&mut FramePool,index:usize,branch:bool,pop:bool,quick:bool,returnable:bool,room:u64)->Option<(Moved,u64)>{
 let control=frame.controls.get(index)?;
 let target=if branch{&control.branch_types}else{&control.result_types};
 let available=values.len().checked_sub(usize::from(pop))?;
 let start=available.checked_sub(target.len()).filter(|start|*start>=control.stack_height)?;
 if !matches_types(&values[start..available],target){return None}
 let looping=branch&&control.kind==ControlKind::Loop;let keep=if looping{index+1}else{index};
 let(height,count)=(control.stack_height,target.len());let returned=control.kind==ControlKind::Function;
 let pc=if looping{control.start_pc}else{control.end_pc+1};let retire=keep==index;
 if returned&&!returnable{return None}
 if quick&&count==0&&!returned&&index+1==frame.controls.len()&&(!retire||control.branch_types.capacity()==0&&control.result_types.capacity()==0){
  if room<1{return None}
  values.truncate(height);if retire{frame.controls.pop();}
  return Some((Moved::At(pc),1))
 }
 if count!=0&&start!=height{return None}
 let popped=&frame.controls[keep..];
 let mut cost=2+popped.iter().map(|label|u64::from(label.branch_types.capacity()>0)+u64::from(label.result_types.capacity()>0)+1).sum::<u64>();
 if returned{
  if !matches!(pool_move(frame.controls.capacity(),&pool.controls),Ok(PoolMove::Recycle))||!matches!(pool_move(frame.locals.capacity(),&pool.locals),Ok(PoolMove::Recycle)){return None}
  cost+=u64::from(frame.controls.capacity()!=0)+u64::from(frame.locals.capacity()!=0)+1;
 }
 if cost>room||!recyclable(pool,popped){return None}
 if pop{values.pop();}
 while frame.controls.len()>keep{let mut label=frame.controls.pop().unwrap();stow(&mut pool.types,&mut label.branch_types);stow(&mut pool.types,&mut label.result_types)}
 values.truncate(height+count);
 Some((if returned{Moved::Returned}else{Moved::At(pc)},cost))
}
/// 🧭️ Gives a returned callee's vectors back to the pool and drops its frame.
pub(super) fn close(frames:&mut Vec<Frame>,pool:&mut FramePool){
 let callee=frames.last_mut().unwrap();
 stow(&mut pool.controls,&mut callee.controls);stow(&mut pool.locals,&mut callee.locals);
 frames.pop();
}
/// 📞️ Admits a defined callee from the pool for the work units of its copied bytes, answering them; none when it would birth storage, grow the frame stack or refuse.
pub(super) fn call(module:&CoreModule,function:u32,indirect:bool,values:&mut Vec<Value>,frames:&mut Vec<Frame>,pool:&mut FramePool,after:usize,room:u64)->Option<u64>{
 let FunctionDecl::Defined{type_index,locals,body,..}=module.functions.get(function as usize)?else{return None};
 let signature=module.types.get(*type_index as usize)?;let parameters=signature.parameters.len();let results=signature.results.len();
 let start=values.len().checked_sub(parameters+usize::from(indirect))?;
 if !matches_types(&values[start..start+parameters],&signature.parameters)||frames.len()==frames.capacity(){return None}
 let count=parameters+locals.len();
 let locals_pooled=pooled(&pool.locals,count,None);let branch_pooled=pooled(&pool.types,results,None);let result_pooled=pooled(&pool.types,results,branch_pooled);let control_pooled=pooled(&pool.controls,1,None);
 let born=born::<Value>(count,locals_pooled).ok()?+born::<ValueType>(results,branch_pooled).ok()?+born::<ValueType>(results,result_pooled).ok()?+born::<ControlFrame>(1,control_pooled).ok()?;
 if born!=0{return None}
 let copied=parameters*size_of::<Value>()+2*results*size_of::<ValueType>()+size_of::<ControlFrame>()+size_of::<Frame>();
 let cost=work_units(copied);let end_pc=body.len().checked_sub(1)?;
 if cost>room{return None}
 let mut local_values=lend(&mut pool.locals,count,locals_pooled);local_values.extend_from_slice(&values[start..start+parameters]);local_values.extend(locals.iter().copied().map(ValueType::zero));
 let mut branch_types=lend(&mut pool.types,results,branch_pooled);branch_types.extend_from_slice(&signature.results);
 let mut result_types=lend(&mut pool.types,results,result_pooled);result_types.extend_from_slice(&signature.results);
 let mut controls=lend(&mut pool.controls,1,control_pooled);controls.push(ControlFrame{kind:ControlKind::Function,start_pc:0,end_pc,stack_height:start,branch_types,result_types});
 frames.last_mut()?.pc=after;
 values.truncate(start);frames.push(Frame{function,pc:0,locals:local_values,stack_base:start,controls});
 Some(cost)
}
