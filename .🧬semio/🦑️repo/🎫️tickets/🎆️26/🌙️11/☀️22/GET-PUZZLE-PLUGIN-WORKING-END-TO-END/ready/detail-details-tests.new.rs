use super::*;
use super::target_list_tests::{adv_list,close_list,grant,denied,chunked,views,retire_lists,adv_diag,settled,nothing,close_diag,take_row,sampled_cuts};
use semio_framework_test_fixtures::fixture_text;
fn law()->serde_json::Value{serde_json::from_str(fixture_text!("../../⚠️diagnostic/🧪️tests/🪧️details/🧫️fixtures/🔣️.json")).unwrap()}
fn id_of(bytes:usize,units:&[&str],salt:usize)->String{let mut text=String::new();let mut index=salt;while text.len()+units[index%units.len()].len()<=bytes{text.push_str(units[index%units.len()]);index+=1}while text.len()<bytes{text.push('x')}text}
fn number(row:&serde_json::Value)->f64{f64::from_bits(u64::from_str_radix(&row["bits"].as_str().unwrap()[2..],16).unwrap())}
fn leaked(text:&str)->&'static str{Box::leak(text.to_owned().into_boxed_str())}
fn started<const N:usize>(spec:RetainedDiagnosticSpec)->RetainedDiagnosticPreparation<N>{let mut prep=RetainedDiagnosticPreparation::<N>::default();prep.start(spec,grant(RetainedDiagnosticPreparation::<N>::start_demand())).unwrap();prep}
fn advance_all<const N:usize>(h:&mut Harness,spec:RetainedDiagnosticSpec,targets:[RetainedDiagnosticTarget<'_>;N],body:usize,probe:bool,name:&str)->(RetainedDiagnosticPreparation<N>,usize){
 let mut prep=started::<N>(spec);let mut turns=0;
 loop{turns+=1;assert!(turns<40000,"{name}");let quote=prep.target_demand(targets,body,4096).unwrap();
  if probe{for short in denied(quote){nothing(&adv_diag(h,&mut prep,targets,body,short),name)}}
  let turn=adv_diag(h,&mut prep,targets,body,grant(quote));if matches!(settled(&turn,quote,name),RetainedCloneStep::Complete(_)){return(prep,turns)}}
}
fn cancelled_everywhere<const N:usize>(spec:RetainedDiagnosticSpec,targets:[RetainedDiagnosticTarget<'_>;N],body:usize,turns:usize,law:&serde_json::Value,name:&str){
 for cut in sampled_cuts(turns,0,body,&law["cancel"]){
  let mut h=Harness::new();let mut prep=started::<N>(spec);
  for _ in 0..cut{let quote=prep.target_demand(targets,body,4096).unwrap();let turn=adv_diag(&mut h,&mut prep,targets,body,grant(quote));if matches!(settled(&turn,quote,name),RetainedCloneStep::Complete(_)){break}}
  close_diag(&mut h,&mut prep);
 }
}

/// 🪧️ Two details and one target print exactly as `format!` prints them, keep out of the target list, and survive one-short grants, every body, chunked sources and cancels.
#[test]
fn diagnostic_details_print_as_is_and_stay_out_of_the_target_list(){
 let law=law();let two=&law["twoDetails"];let units:Vec<&str>=law["units"].as_array().unwrap().iter().map(|u|u.as_str().unwrap()).collect();let chars=law["chunkChars"].as_u64().unwrap() as usize;
 let(prefix,middle,suffix,end)=(two["prefix"].as_str().unwrap(),two["middle"].as_str().unwrap(),two["suffix"].as_str().unwrap(),two["end"].as_str().unwrap());
 use RetainedDiagnosticPart::*;
 let spec=RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.handle-missing",&[Text(leaked(prefix)),Detail(0),Text(leaked(middle)),Detail(1),Text(leaked(suffix)),Target(2),Text(leaked(end))]);
 for triple in two["triples"].as_array().unwrap(){let sizes:Vec<usize>=triple.as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as usize).collect();
  let ids:Vec<String>=sizes.iter().enumerate().map(|(i,n)|id_of(*n,&units,i)).collect();
  for contiguous in [true,false]{for body in law["bodies"].as_array().unwrap(){let body=body.as_u64().unwrap() as usize;
   if body<4&&sizes.iter().sum::<usize>()>3000{continue}
   let name=format!("{sizes:?} {contiguous} {body}");let mut h=Harness::new();let lists=chunked(&ids,chars);let vs=views(contiguous,&ids,&lists);
   let targets=[RetainedDiagnosticTarget::Text(vs[0]),RetainedDiagnosticTarget::Text(vs[1]),RetainedDiagnosticTarget::Text(vs[2])];
   let(mut prep,turns)=advance_all(&mut h,spec,targets,body,body==4096,&name);
   let row=take_row(&mut h,&mut prep);assert_eq!(row.2,format!("{prefix}{}{middle}{}{suffix}{}{end}",ids[0],ids[1],ids[2]),"{name}");assert_eq!(row.3,vec![ids[2].clone()],"{name}");assert_eq!(row.1,"mutation.handle-missing");
   close_diag(&mut h,&mut prep);drop(prep);
   cancelled_everywhere(spec,targets,body,turns,&law,&name);retire_lists(&mut h,lists);
  }}
 }
}

/// 🪧️ A single detail as long as one page prints as itself with an empty target list, and a message that overflows the row bound is refused before any allocation.
#[test]
fn diagnostic_single_detail_of_any_length_prints_as_is_and_overflow_is_refused(){
 let law=law();let units:Vec<&str>=law["units"].as_array().unwrap().iter().map(|u|u.as_str().unwrap()).collect();let chars=law["chunkChars"].as_u64().unwrap() as usize;
 use RetainedDiagnosticPart::*;
 for length in law["singleDetail"]["lengths"].as_array().unwrap(){let length=length.as_u64().unwrap() as usize;let ids=vec![id_of(length,&units,1)];
  for contiguous in [true,false]{for body in [4096usize,3]{
   let name=format!("single {length} {contiguous} {body}");let mut h=Harness::new();let lists=chunked(&ids,chars);let vs=views(contiguous,&ids,&lists);
   let(mut prep,_)=advance_all(&mut h,RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.detail",&[Detail(0)]),[RetainedDiagnosticTarget::Text(vs[0])],body,false,&name);
   let row=take_row(&mut h,&mut prep);assert_eq!(row.2,ids[0],"{name}");assert!(row.3.is_empty(),"{name}");close_diag(&mut h,&mut prep);drop(prep);retire_lists(&mut h,lists);
  }}
 }
 let ids=vec![id_of(4096,&units,0)];let mut h=Harness::new();let vs=[TextReadView::from_str(&ids[0])];
 let mut prep=started::<1>(RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.detail",&[Detail(0),Text("!")]));let mut refused=false;
 for _ in 0..40000{match prep.target_demand([RetainedDiagnosticTarget::Text(vs[0])],4096,4096){Ok(quote)=>{adv_diag(&mut h,&mut prep,[RetainedDiagnosticTarget::Text(vs[0])],4096,grant(quote));}Err(error)=>{assert_eq!(error.kind,semio_framework_value::ValueRefusalKind::OwnershipLimit);refused=true;break}}}
 assert!(refused);close_diag(&mut h,&mut prep);
}

/// 🔢️ A number prints exactly what Rust's `{}` prints for that f64, as a detail and as a listed target, under every body, one-short grant and cancel point.
#[test]
fn diagnostic_numbers_print_exactly_like_rust_display(){
 let law=law();let prefix=law["numberPrefix"].as_str().unwrap();use RetainedDiagnosticPart::*;
 let as_detail=RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.number",&[Text(leaked(prefix)),Detail(0)]);let as_target=RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.number",&[Target(0)]);
 for row in law["numbers"].as_array().unwrap(){let value=number(row);let expected=format!("{value}");assert_eq!(row["text"].as_str().unwrap(),expected,"fixture text against std for {}",row["bits"]);
  for body in law["bodies"].as_array().unwrap(){let body=body.as_u64().unwrap() as usize;let name=format!("{expected} {body}");
   let mut h=Harness::new();let targets=[RetainedDiagnosticTarget::Number(value)];
   let(mut prep,turns)=advance_all(&mut h,as_detail,targets,body,body==4096,&name);let taken=take_row(&mut h,&mut prep);assert_eq!(taken.2,format!("{prefix}{expected}"),"{name}");assert!(taken.3.is_empty(),"{name}");close_diag(&mut h,&mut prep);drop(prep);
   cancelled_everywhere(as_detail,targets,body,turns,&law,&name);
   if body==4096{let(mut listed,_)=advance_all(&mut h,as_target,targets,body,false,&name);let taken=take_row(&mut h,&mut listed);assert_eq!(taken.2,expected,"{name}");assert_eq!(taken.3,vec![expected.clone()],"{name}");close_diag(&mut h,&mut listed);}
  }
 }
}

/// 📏️ The inline number buffer is derived from the longest f64 text: the smallest subnormal is the longest, and a seeded sweep of bit patterns never exceeds it.
#[test]
fn diagnostic_number_buffer_holds_the_longest_f64_text(){
 let law=law();let longest=format!("{}",-f64::from_bits(1));assert_eq!(longest.len(),1+2+323+1);assert!(longest.len()<=RETAINED_DIAGNOSTIC_NUMBER_BYTES);
 assert_eq!(format!("{}",f64::MAX).len(),309);assert!(format!("{}",-f64::MIN_POSITIVE).len()<=RETAINED_DIAGNOSTIC_NUMBER_BYTES);
 let mut state=law["bufferSweep"]["seed"].as_u64().unwrap();let mut most=0;
 for _ in 0..law["bufferSweep"]["count"].as_u64().unwrap(){state^=state<<13;state^=state>>7;state^=state<<17;let text=format!("{}",f64::from_bits(state));most=most.max(text.len());assert!(text.len()<=RETAINED_DIAGNOSTIC_NUMBER_BYTES,"{text}");}
 assert!(most>0);
 let mut h=Harness::new();for bits in [1u64,state,0x8000_0000_0000_0001,0x0000_2e05_5c9a_3f6c]{let value=f64::from_bits(bits);let expected=format!("{value}");let(mut prep,_)=advance_all(&mut h,RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.number",&[RetainedDiagnosticPart::Detail(0)]),[RetainedDiagnosticTarget::Number(value)],4096,false,&expected);assert_eq!(take_row(&mut h,&mut prep).2,expected);close_diag(&mut h,&mut prep);}
}

/// 🚫️ A detail names a target slot: one beyond the declared targets is refused when the declaration starts.
#[test]
fn diagnostic_detail_without_a_slot_is_refused_at_start(){
 let mut prep=RetainedDiagnosticPreparation::<1>::default();assert!(prep.start(RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.detail",&[RetainedDiagnosticPart::Detail(1)]),grant(RetainedDiagnosticPreparation::<1>::start_demand())).is_err());
 let mut none=RetainedDiagnosticPreparation::<0>::default();assert!(none.start(RetainedDiagnosticSpec::with_parts(Severity::Error,"mutation.detail",&[RetainedDiagnosticPart::Detail(0)]),grant(RetainedDiagnosticPreparation::<0>::start_demand())).is_err());
 let mut h=Harness::new();close_diag(&mut h,&mut prep);close_diag(&mut h,&mut none);
}

struct ListPipe<'a>{list:RetainedDiagnosticList,diag:RetainedDiagnosticPreparation<1>,ids:&'a[TextReadView<'a>],detail:TextReadView<'a>,total:usize,body:usize,started:bool,listed:usize}
impl<'a> ListPipe<'a>{
 fn new(ids:&'a[TextReadView<'a>],detail:TextReadView<'a>,total:usize,body:usize)->Self{Self{list:RetainedDiagnosticList::new(ids.len()),diag:Default::default(),ids,detail,total,body,started:false,listed:0}}
 fn source(&self)->Option<TextReadView<'a>>{self.list.needs_source().then(||self.ids[self.list.len()])}
 fn quote(&self,)->RetirementDemand{if !self.started&&!self.list.is_done(){return self.list.demand(self.source(),self.body,4096).unwrap()}if !self.started{return RetainedDiagnosticPreparation::<1>::start_list_demand()}self.diag.target_demand([RetainedDiagnosticTarget::Text(self.detail)],self.body,4096).unwrap()}
 fn turn(&mut self,h:&mut Harness,spec:RetainedDiagnosticSpec,g:RetainedCloneGrant)->(Recorded,bool){
  if !self.started&&!self.list.is_done(){let source=self.source();return(adv_list(h,&mut self.list,source,self.body,g),false)}
  if !self.started{let(progress,heap)=observe(||self.diag.start_list(spec,self.total,&mut self.list,g).unwrap());self.started=progress!=Default::default();return(Recorded{result:Ok(RetainedCloneStep::Progress(progress)),work:0,heap,marker:None},false)}
  let turn=adv_diag(h,&mut self.diag,[RetainedDiagnosticTarget::Text(self.detail)],self.body,g);let done=matches!(turn.result,Ok(RetainedCloneStep::Complete(_)));(turn,done)
 }
 fn close(&mut self,h:&mut Harness){close_list(h,&mut self.list);close_diag(h,&mut self.diag)}
}
fn list_spec()->RetainedDiagnosticSpec{use RetainedDiagnosticPart::*;RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.partial",&[ListCount,Text(" of "),TotalCount,Text(" target(s) must not repeat \""),Detail(0),Text("\": "),ListJoined])}

/// 🪧️ A variable target list with one detail in the text prints the cold message, lists exactly its ids, and survives one-short grants, every body, chunked sources and cancels.
#[test]
fn diagnostic_target_list_with_a_detail_equals_format_join(){
 let law=law();let units:Vec<&str>=law["units"].as_array().unwrap().iter().map(|u|u.as_str().unwrap()).collect();let chars=law["chunkChars"].as_u64().unwrap() as usize;let extra=law["list"]["totalExtra"].as_u64().unwrap() as usize;
 for count in law["list"]["counts"].as_array().unwrap(){let count=count.as_u64().unwrap() as usize;for length in law["list"]["detailLengths"].as_array().unwrap(){let length=length.as_u64().unwrap() as usize;
  let mut ids:Vec<String>=(0..count).map(|k|id_of(k%7,&units,k)).collect();ids.push(id_of(length,&units,2));let detail_at=ids.len()-1;let detail=ids.pop().unwrap();let _=detail_at;
  for contiguous in [true,false]{for body in law["list"]["bodies"].as_array().unwrap(){let body=body.as_u64().unwrap() as usize;
   if body<4&&(length>64||count>64){continue}
   let name=format!("list {count} detail {length} {contiguous} {body}");let mut h=Harness::new();let all:Vec<String>=ids.iter().cloned().chain(std::iter::once(detail.clone())).collect();let lists=chunked(&all,chars);let vs=views(contiguous,&all,&lists);let(id_views,detail_view)=(&vs[..count],vs[count]);let total=count+extra;
   let mut pipe=ListPipe::new(id_views,detail_view,total,body);let mut turns=0;
   loop{turns+=1;assert!(turns<40000,"{name}");let quote=pipe.quote();
    if body==4096&&count<=2{for short in denied(quote){let(turn,_)=pipe.turn(&mut h,list_spec(),short);nothing(&turn,&name)}}
    let(turn,done)=pipe.turn(&mut h,list_spec(),grant(quote));let step=settled(&turn,quote,&name);if !pipe.started{pipe.listed+=1}if done{assert!(matches!(step,RetainedCloneStep::Complete(_)));break}}
   let row=take_row(&mut h,&mut pipe.diag);assert_eq!(row.2,format!("{count} of {total} target(s) must not repeat \"{detail}\": {}",ids.join(", ")),"{name}");assert_eq!(row.3,ids,"{name}");
   pipe.close(&mut h);let listed=pipe.listed;drop(pipe);
   for cut in sampled_cuts(turns,listed,body,&law["cancel"]){let mut h=Harness::new();let mut pipe=ListPipe::new(id_views,detail_view,total,body);for _ in 0..cut{let quote=pipe.quote();let(turn,done)=pipe.turn(&mut h,list_spec(),grant(quote));settled(&turn,quote,&name);if done{break}}pipe.close(&mut h)}
   retire_lists(&mut h,lists);
  }}
 }}
}

/// 📥️ One finished message moves into spare capacity of a caller list with the freed row vector in the receipt; a short grant changes nothing and a full list is refused.
#[test]
fn diagnostic_take_into_moves_the_message_with_the_freed_row_vector_accounted(){
 use RetainedDiagnosticPart::*;let spec=RetainedDiagnosticSpec::with_parts(Severity::Warning,"mutation.detail",&[Text("seen "),Detail(0)]);let mut h=Harness::new();let id=String::from("é-id");
 let(mut prep,_)=advance_all(&mut h,spec,[RetainedDiagnosticTarget::Text(TextReadView::from_str(&id))],4096,false,"take");
 let quote=RetainedDiagnosticPreparation::<1>::take_into_demand();let mut into:Vec<MutationMessage>=Vec::new();
 let(result,heap)=observe(||prep.take_into(&mut into,grant(quote)));assert!(result.result.is_err());assert!(into.is_empty());let _=heap;
 let mut into=Vec::with_capacity(3);into.push(MutationMessage{level:Severity::Error,code:semio_framework_diagnostic::FaultCode(String::new()),message:String::new(),target:Vec::new(),op_index:None});
 for short in [RetainedCloneGrant{maximum_items:0,..grant(quote)},RetainedCloneGrant{maximum_copy_bytes:quote.copy_bytes-1,..grant(quote)},RetainedCloneGrant{maximum_release_bytes:quote.release_bytes-1,..grant(quote)},RetainedCloneGrant{maximum_depth:0,..grant(quote)}]{let(result,heap)=observe(||prep.take_into(&mut into,short));assert!(result.result.unwrap().is_none());assert_eq!(heap,(0,0));assert_eq!(into.len(),1)}
 let(result,heap)=observe(||prep.take_into(&mut into,grant(quote)));let progress=result.result.unwrap().unwrap();assert!(progress.fits(grant(quote)));assert_eq!(heap,(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(progress.released_bytes,size_of::<MutationMessage>());
 assert_eq!(into.len(),2);assert_eq!(into[1].message,"seen é-id");assert!(into[1].target.is_empty());assert_eq!(into[1].code.0,"mutation.detail");
 close_diag(&mut h,&mut prep);let mut ledger=MutationMessageLedgerRetirement::new(String::new(),into);while !ledger.terminal_is_empty(){let quote=grant(RetirementDemand{copy_bytes:ledger.next_copy_byte_demand(),capacity_bytes:ledger.next_capacity_byte_demand(4096).unwrap(),release_bytes:ledger.next_release_byte_demand().unwrap(),depth:ledger.next_depth_demand().unwrap()});ledger.close_step(quote).unwrap();}
}
