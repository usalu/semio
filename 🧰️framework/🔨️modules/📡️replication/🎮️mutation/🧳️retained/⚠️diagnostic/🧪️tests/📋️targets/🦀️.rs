use super::*;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::PagedList;
pub(crate) type Chunks=PagedList<String,{usize::MAX}>;
pub(crate) fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
pub(crate) fn denied(quote:RetirementDemand)->Vec<RetainedCloneGrant>{let g=grant(quote);[RetainedCloneGrant{maximum_items:0,..g},RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_capacity_bytes:g.maximum_capacity_bytes.saturating_sub(1),..g},RetainedCloneGrant{maximum_depth:g.maximum_depth.saturating_sub(1),..g}].into_iter().filter(|d|*d!=g).collect()}
fn law()->serde_json::Value{serde_json::from_str(fixture_text!("../../⚠️diagnostic/🧪️tests/📋️targets/🧫️fixtures/🔣️.json")).unwrap()}
pub(crate) fn cycled(count:usize,units:&[&str],cycle:&[usize])->Vec<String>{(0..count).map(|k|units[k%units.len()].repeat(cycle[k%cycle.len()])).collect()}
pub(crate) fn chunked(ids:&[String],chars:usize)->Vec<(Chunks,usize)>{ids.iter().map(|id|{let cs:Vec<char>=id.chars().collect();(Chunks::try_from_iter(cs.chunks(chars).map(|c|c.iter().collect::<String>())).unwrap(),id.len())}).collect()}
pub(crate) fn views<'a>(contiguous:bool,ids:&'a[String],lists:&'a[(Chunks,usize)])->Vec<TextReadView<'a>>{if contiguous{ids.iter().map(|id|TextReadView::from_str(id)).collect()}else{lists.iter().map(|(list,len)|TextReadView::from_chunks(list,*len)).collect()}}
pub(crate) fn retire_lists(h:&mut Harness,lists:Vec<(Chunks,usize)>){for(list,_)in lists{h.retire(list)}}
pub(crate) fn adv_list(h:&mut Harness,o:&mut RetainedDiagnosticList,v:Option<TextReadView<'_>>,body:usize,g:RetainedCloneGrant)->Recorded{h.turn(g,4096,&mut|e,r,rec|if rec{o.recover_advance_into(v,body,4096,e,r)}else{o.advance_into(v,body,4096,e,r)})}
pub(crate) fn adv_diag<const N:usize>(h:&mut Harness,o:&mut RetainedDiagnosticPreparation<N>,t:[RetainedDiagnosticTarget<'_>;N],body:usize,g:RetainedCloneGrant)->Recorded{h.turn(g,4096,&mut|e,r,rec|if rec{o.recover_advance_targets_into(t,body,4096,e,r)}else{o.advance_targets_into(t,body,4096,e,r)})}
pub(crate) fn settled(turn:&Recorded,quote:RetirementDemand,name:&str)->RetainedCloneStep{assert!(turn.work<=4096,"{name}");let step=*turn.result.as_ref().unwrap_or_else(|e|panic!("{name}: {e:?}"));assert!(step.progress().fits(grant(quote)),"{name}");assert_eq!(turn.heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes),"{name}");step}
pub(crate) fn nothing(turn:&Recorded,name:&str){assert_eq!(turn.heap,(0,0),"{name}");assert_eq!(turn.result.as_ref().ok().unwrap().progress(),Default::default(),"{name}");}
pub(crate) fn close_list(h:&mut Harness,o:&mut RetainedDiagnosticList){o.begin_close();let mut turns=0;while !o.terminal_is_empty(){turns+=1;assert!(turns<10000);let quote=o.close_demand(4096).unwrap();let units=o.close_work_demand(4096).unwrap();let turn=h.turn(grant(quote),units,&mut|e,r,rec|if rec{o.recover_close_into(4096,e,r)}else{o.close_into(4096,e,r)});;assert!(turn.work>0||turn.result.as_ref().is_ok_and(|s|s.progress().copied_bytes>0),"close list made no progress under quote {quote:?} units {units}");settled(&turn,quote,"close list");}}
pub(crate) fn close_diag<const N:usize>(h:&mut Harness,o:&mut RetainedDiagnosticPreparation<N>){o.begin_close();let mut turns=0;while !o.terminal_is_empty(){turns+=1;assert!(turns<10000);let quote=o.close_demand(4096).unwrap();let units=o.close_work_demand(4096).unwrap();let turn=h.turn(grant(quote),units,&mut|e,r,rec|if rec{o.recover_close_into(4096,e,r)}else{o.close_into(4096,e,r)});assert!(turn.work>0||turn.result.as_ref().is_ok_and(|s|s.progress().copied_bytes>0),"close diagnostic made no progress under quote {quote:?} units {units}");settled(&turn,quote,"close diagnostic");}}
pub(crate) fn take_row<const N:usize>(h:&mut Harness,o:&mut RetainedDiagnosticPreparation<N>)->(Severity,String,String,Vec<String>){
 let quote=grant(RetirementDemand{copy_bytes:size_of::<Vec<MutationMessage>>(),depth:1,..Default::default()});let(rows,receipt)=o.take(quote).result.unwrap().unwrap();assert!(receipt.fits(quote));assert_eq!(rows.len(),1);let row=(rows[0].level,rows[0].code.0.clone(),rows[0].message.clone(),rows[0].target.clone());
 let mut ledger=MutationMessageLedgerRetirement::new(String::new(),rows);while !ledger.terminal_is_empty(){let quote=grant(RetirementDemand{copy_bytes:ledger.next_copy_byte_demand(),capacity_bytes:ledger.next_capacity_byte_demand(4096).unwrap(),release_bytes:ledger.next_release_byte_demand().unwrap(),depth:ledger.next_depth_demand().unwrap()});let(step,heap)=observe(||ledger.close_step(quote).unwrap());assert_eq!(heap,(step.progress().retained_capacity_bytes,step.progress().released_bytes));}
 let _=h;row
}
fn spec()->RetainedDiagnosticSpec{use RetainedDiagnosticPart::*;RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.partial",&[ListCount,Text(" of "),TotalCount,Text(" target(s) skipped ("),Text("not in this document"),Text("): "),ListJoined])}
pub(crate) fn oracle(ids:&[String],total:usize)->String{format!("{} of {} target(s) skipped ({}): {}",ids.len(),total,"not in this document",ids.join(", "))}

struct Pipeline<'a>{list:RetainedDiagnosticList,diag:RetainedDiagnosticPreparation<0>,views:&'a[TextReadView<'a>],total:usize,body:usize,started:bool,work:Vec<u128>,listed:usize}
impl<'a> Pipeline<'a>{
 fn new(views:&'a[TextReadView<'a>],total:usize,body:usize)->Self{Self{list:RetainedDiagnosticList::new(views.len()),diag:Default::default(),views,total,body,started:false,work:Vec::new(),listed:0}}
 fn source(&self)->Option<TextReadView<'a>>{self.list.needs_source().then(||self.views[self.list.len()])}
 fn quote(&self)->RetirementDemand{if !self.started&&!self.list.is_done(){return self.list.demand(self.source(),self.body,4096).unwrap()}if !self.started{return RetainedDiagnosticPreparation::<0>::start_list_demand()}self.diag.target_demand([],self.body,4096).unwrap()}
 fn turn(&mut self,h:&mut Harness,g:RetainedCloneGrant)->(Recorded,bool){
  if !self.started&&!self.list.is_done(){let source=self.source();let t=adv_list(h,&mut self.list,source,self.body,g);return(t,false)}
  if !self.started{let(progress,heap)=observe(||self.diag.start_list(spec(),self.total,&mut self.list,g).unwrap());self.started=progress!=Default::default();return(Recorded{result:Ok(RetainedCloneStep::Progress(progress)),work:0,heap,marker:None},false)}
  let t=adv_diag(h,&mut self.diag,[],self.body,g);let done=matches!(t.result,Ok(RetainedCloneStep::Complete(_)));(t,done)
 }
 fn close(&mut self,h:&mut Harness){close_list(h,&mut self.list);close_diag(h,&mut self.diag)}
}
fn drive<'a>(h:&mut Harness,p:&mut Pipeline<'a>,name:&str,probe:bool)->usize{
 let mut turns=0;loop{turns+=1;assert!(turns<20000,"{name}");let quote=p.quote();
  if probe{for d in denied(quote){let(t,_)=p.turn(h,d);nothing(&t,name)}}
  let(t,done)=p.turn(h,grant(quote));let step=settled(&t,quote,name);p.work.push(t.work);if !p.started{p.listed+=1}if done{assert!(matches!(step,RetainedCloneStep::Complete(_)));return turns}}
}
fn cancel<'a>(h:&mut Harness,views:&'a[TextReadView<'a>],total:usize,body:usize,cut:usize,name:&str){let mut p=Pipeline::new(views,total,body);for _ in 0..cut{let quote=p.quote();let(t,done)=p.turn(h,grant(quote));settled(&t,quote,name);if done{break}}p.close(h)}

pub(crate) fn sampled_cuts(turns:usize,listed:usize,body:usize,law:&serde_json::Value)->Vec<usize>{
 let field=|name:&str|law[name].as_u64().unwrap() as usize;
 if turns<=field("full"){return(0..turns).collect()}
 let wanted=if body<4{field("smallBodyStride")}else{field("stride")};
 let mut cuts:Vec<usize>=(0..field("edge")).chain(turns.saturating_sub(field("edge"))..turns).chain((listed.saturating_sub(1)..=listed+1).filter(|c|*c<turns)).chain((0..turns).step_by((turns/wanted).max(1))).collect();
 cuts.sort_unstable();cuts.dedup();cuts
}

/// 📋️ A target list of any count equals the cold joined message and target list, over every source form, window size and one-short grant. Cases up to the fixture's `cancel.full` turns are cancelled at every turn; longer cases are sampled: the first and last `cancel.edge` turns, the phase changes around the end of the list phase and an even stride.
#[test]
fn diagnostic_target_list_equals_format_join_and_closes_at_every_turn(){
 let law=law();let extra=law["totalExtra"].as_u64().unwrap() as usize;let cancel_law=&law["cancel"];let chars=law["chunkChars"].as_u64().unwrap() as usize;
 let units:Vec<&str>=law["units"].as_array().unwrap().iter().map(|u|u.as_str().unwrap()).collect();let cycle:Vec<usize>=law["lengthCycle"].as_array().unwrap().iter().map(|u|u.as_u64().unwrap() as usize).collect();
 let mut cases:Vec<(String,Vec<String>)>=law["counts"].as_array().unwrap().iter().map(|c|{let n=c.as_u64().unwrap() as usize;(format!("count-{n}"),cycled(n,&units,&cycle))}).collect();
 for l in law["byteLengths"].as_array().unwrap(){let l=l.as_u64().unwrap() as usize;cases.push((format!("bytes-{l}"),vec!["x".repeat(l),if l>=2{"é".repeat(l/2)}else{String::new()},"🧱".repeat(l/4)]))}
 for(name,ids)in &cases{for contiguous in [true,false]{for body in law["bodies"].as_array().unwrap(){let body=body.as_u64().unwrap() as usize;
  if body<4&&ids.iter().map(String::len).sum::<usize>()>9000{continue}
  let id=format!("{name} {contiguous} {body}");let mut h=Harness::new();let lists=chunked(ids,chars);let vs=views(contiguous,ids,&lists);let total=ids.len()+extra;
  let mut p=Pipeline::new(&vs,total,body);let turns=drive(&mut h,&mut p,&id,body==4096&&ids.len()<=2||body==4096&&name.starts_with("count-6"));
  let row=take_row(&mut h,&mut p.diag);assert_eq!(row.2,oracle(ids,total),"{id}");assert_eq!(&row.3,ids,"{id}");assert_eq!(row.0,Severity::Warning);assert_eq!(row.1,"mutation.partial");
  let p_listed=p.listed;p.close(&mut h);drop(p);
  for cut in sampled_cuts(turns,p_listed,body,cancel_law){cancel(&mut h,&vs,total,body,cut,&id)}
  drop(vs);retire_lists(&mut h,lists);
 }}}
}

/// ⛽️ Work per turn does not depend on how many ids the list holds.
#[test]
fn diagnostic_target_list_work_per_turn_is_independent_of_the_count(){
 let law=law();let id=law["independence"]["id"].as_str().unwrap();let mut shapes=Vec::new();
 for count in law["independence"]["counts"].as_array().unwrap(){let count=count.as_u64().unwrap() as usize;let ids=vec![id.to_owned();count];let mut h=Harness::new();let vs:Vec<TextReadView<'_>>=ids.iter().map(|id|TextReadView::from_str(id)).collect();
  let mut p=Pipeline::new(&vs,count,4096);drive(&mut h,&mut p,"independence",false);
  let(listing,message)=p.work.split_at(p.listed.saturating_sub(1));let mut distinct:Vec<u128>=listing.to_vec();distinct.sort();distinct.dedup();
  assert!(p.work.iter().all(|work|*work<=u128::from(law["workBoundPerTurn"].as_u64().unwrap())));shapes.push((distinct,*message.iter().max().unwrap()));
  let row=take_row(&mut h,&mut p.diag);assert_eq!(row.2,oracle(&ids,count));p.close(&mut h);
 }
 assert_eq!(shapes[0],shapes[1]);
}

/// 🪟️ A text target copies any source into its string, splitting characters across windows without loss.
#[test]
fn diagnostic_text_targets_equal_format_over_windows_and_sources(){
 use RetainedDiagnosticPart::*;let law=law();let chars=law["chunkChars"].as_u64().unwrap() as usize;
 for case in law["text"].as_array().unwrap(){
  let name=case["name"].as_str().unwrap();let ids:Vec<String>=case["ids"].as_array().unwrap().iter().map(|v|match v.as_str(){Some(s)=>s.to_owned(),None=>v["unit"].as_str().unwrap().repeat(v["repeat"].as_u64().unwrap() as usize)}).collect();
  for contiguous in [true,false]{for body in [4096usize,3,1]{
   if body<4&&ids.iter().map(String::len).sum::<usize>()>64{continue}
   let id=format!("{name} {contiguous} {body}");let lists=chunked(&ids,chars);let vs=views(contiguous,&ids,&lists);let targets=[RetainedDiagnosticTarget::Text(vs[0]),RetainedDiagnosticTarget::Text(vs[1])];
   let declaration=RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.target-missing",&[Text("Entity \""),Target(0),Text("\" and \""),Target(1),Text("\" not found")]);
   let mut run=|cut:Option<usize>|{let mut h=Harness::new();let mut owner=RetainedDiagnosticPreparation::<2>::default();owner.start(declaration,grant(RetainedDiagnosticPreparation::<2>::start_demand())).unwrap();let mut turns=0;let mut finished=false;
    while !finished&&cut.is_none_or(|cut|turns<cut){turns+=1;assert!(turns<20000,"{id}");let quote=owner.target_demand(targets,body,4096).unwrap_or_else(|e|panic!("{id}: {e:?}"));
     for d in denied(quote){nothing(&adv_diag(&mut h,&mut owner,targets,body,d),&id)}
     let t=adv_diag(&mut h,&mut owner,targets,body,grant(quote));finished=matches!(settled(&t,quote,&id),RetainedCloneStep::Complete(_));}
    if cut.is_none(){let row=take_row(&mut h,&mut owner);assert_eq!(row.2,format!("Entity \"{}\" and \"{}\" not found",ids[0],ids[1]),"{id}");assert_eq!(row.3,ids,"{id}");}
    close_diag(&mut h,&mut owner);turns};
   let turns=run(None);for cut in (0..turns).filter(|cut|turns<=200||cut%53==0||cut+1>=turns){run(Some(cut));}
   drop(targets);drop(vs);let mut h=Harness::new();retire_lists(&mut h,lists);
  }}
 }
}

/// 🧩️ A list diagnostic without targets states a zero count and refuses list parts without a list.
#[test]
fn diagnostic_list_parts_refuse_without_a_list_and_print_zero(){
 let mut owner=RetainedDiagnosticPreparation::<0>::default();assert!(owner.start(spec(),grant(RetainedDiagnosticPreparation::<0>::start_demand())).is_err());let mut h=Harness::new();close_diag(&mut h,&mut owner);
 let mut fixed=RetainedDiagnosticPreparation::<1>::default();assert!(fixed.start_list(spec(),0,&mut RetainedDiagnosticList::new(0),grant(RetainedDiagnosticPreparation::<1>::start_list_demand())).is_err());close_diag(&mut h,&mut fixed);
}

/// 🪪️ A partial target cannot switch sources, and a short transfer leaves its owner untouched.
#[test]
fn diagnostic_single_target_keeps_its_source_and_quotes_the_released_spine(){
 let first=String::from("éx");let other=String::from("éx");let source=TextReadView::from_str(&first);let changed=TextReadView::from_str(&other);let mut h=Harness::new();let mut list=RetainedDiagnosticList::new(1);
 let quote=list.demand(None,1,4096).unwrap();settled(&adv_list(&mut h,&mut list,None,1,grant(quote)),quote,"reserve");
 let quote=list.demand(Some(source),1,4096).unwrap();settled(&adv_list(&mut h,&mut list,Some(source),1,grant(quote)),quote,"bind");
 assert!(list.demand(Some(changed),1,4096).is_err());
 while !list.is_done(){let quote=list.demand(Some(source),1,4096).unwrap();settled(&adv_list(&mut h,&mut list,Some(source),1,grant(quote)),quote,"copy");}
 assert_eq!(list.joined_bytes(),first.len());let quote=list.take_single_demand().unwrap();let short=RetainedCloneGrant{maximum_release_bytes:quote.release_bytes-1,..grant(quote)};
 let (denied,heap)=observe(||list.take_single(short).unwrap());assert!(denied.is_none());assert_eq!(heap,(0,0));assert!(list.is_done());
 let (taken,heap)=observe(||list.take_single(grant(quote)).unwrap().unwrap());assert_eq!(taken.0,first);assert_eq!(heap,(0,taken.1.released_bytes));assert!(taken.1.fits(grant(quote)));close_list(&mut h,&mut list);
}
