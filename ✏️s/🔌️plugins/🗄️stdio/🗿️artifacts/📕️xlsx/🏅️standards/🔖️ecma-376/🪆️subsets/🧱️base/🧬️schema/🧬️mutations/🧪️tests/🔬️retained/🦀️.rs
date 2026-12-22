//! 🧪 Native retained replacement preparation, inverse and original factory retirement.
use semio_framework_value_native_decoding_loan::NativeDecodeWithRetirement;
#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/🧪️tests/source-bank.rs"] mod source_bank;
#[path = "../../../🔺️diff/🧪️tests/🔬️central-owner/native-outcome-close.rs"] mod native_outcome_close;
use std::{mem::size_of,sync::Arc};
use semio_framework_replication_retained::retained::{RetainedMutationCloseContext,RetainedMutationDecision,RetainedMutationPreparation};
use semio_framework_value::{ArtifactOwnedValueRetirementFactory,OriginalRetirementFailure,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneRef,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,native_decoding::{NativeDecodeControl,NativeDecodeRetirementRecipient,NativeReceivingEffect,NativeReceivingEffectPoll},retirement::RetireOwned,retained_clone::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::xlsx_cell_address;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx,diff::XlsxDiff,snapshot::{XlsxCellValue,XlsxSheet,XlsxSnapshot,XlsxWorkbook},vocabulary::SML_NS};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{set_cell::SetCell,XlsxMutation};
use semio_s_artifact_stdio_xlsx_base_retained_store::RetainedReplacement;
use semio_s_artifact_stdio_xml::{schema::snapshot::XmlNode,standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text};
use source_bank::Bank;

type Owner=RetainedReplacement<XlsxMutation>;
type Factory=Arc<dyn ArtifactOwnedValueRetirementFactory<XlsxMutation>>;
const BODY:usize=4096;
const WORK:u64=4096;
const TURNS:usize=200_000;
fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn wide()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn poll_ok<E:semio_framework_value::native_decoding::NativeReceivingEffectError+std::fmt::Debug>(poll:NativeReceivingEffectPoll<E>)->Option<RetainedCloneStep>{
    match poll{NativeReceivingEffectPoll::Pending{..}=>None,NativeReceivingEffectPoll::Complete(turn)=>Some(turn.result.expect("native action"))}
}
fn birth_ok(poll:OriginalRetirementPoll){if let RetainedWorkPoll::Complete(turn)=poll{assert!(turn.result.is_ok(),"native Birth retirement");}}
fn retire<T:RetireOwned>(bank:&mut Bank,native:&mut NativeDecodeControl<'_>,value:&mut Option<T>){
    use native_outcome_close::OutcomeAdvance;
    let mut close=native_outcome_close::NativeOutcomeClose::default();
    for _ in 0..TURNS{match close.advance(bank,native,value,BODY,wide()).unwrap(){
        OutcomeAdvance::Complete=>{close.finish();return},OutcomeAdvance::Begin(p)=>{let _=poll_ok(p);},OutcomeAdvance::Birth(p)=>birth_ok(p),OutcomeAdvance::Action(p)=>{let _=poll_ok(p);}
    }}panic!("native value retirement did not finish")
}
#[derive(Clone,Copy)]enum Phase{Decision,Inverse,Close}
struct Call<'turn,'source>{owner:&'turn mut Owner,mutation:RetainedCloneRef<'turn,XlsxMutation>,snapshot:RetainedCloneRef<'turn,XlsxSnapshot>,diff:Option<RetainedCloneRef<'turn,XlsxDiff>>,factory:&'turn Factory,control:&'turn mut NativeDecodeControl<'source>,source:Option<OriginalSourceTurnIdentity>,phase:Phase,body:usize,maximum:u64}
struct Producer;
impl Producer{
    fn forward<'reply>(call:&mut Call<'_,'_>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,RetainedCloneStep,OriginalRetirementFailure>,recover:bool)->Result<OriginalEffectReplyComplete<'reply,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{
        match call.phase{
            Phase::Decision=>call.owner.decide_reply(call.mutation,call.snapshot,call.body,call.maximum,effect,reply,recover),
            Phase::Inverse=>call.owner.inverse_reply(call.mutation,call.snapshot,call.diff.ok_or_else(||ValueError::invariant("test diff missing"))?,call.body,call.maximum,effect,reply,recover),
            Phase::Close=>{
                let context=RetainedMutationCloseContext{mutations:call.factory};
                if call.owner.requires_original_control(){
                    call.control.with_retirement::<_,ValueError>(effect.grant(),|retirement|retirement.with_original_close(|loan|call.owner.close_reply(context,Some(loan),call.body,effect,reply,recover)))
                }else{call.owner.close_reply(context,None,call.body,effect,reply,recover)}
            }
        }
    }
}
impl OriginalEffectProducer for Producer{
    type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;
    type Context<'turn,'source>=Call<'turn,'source> where 'source:'turn;
    fn validate_context<'turn,'source>(&self,_:&Self::Context<'turn,'source>)->Result<(),ValueError> where 'source:'turn{Ok(())}
    fn source_turn<'turn,'source>(&self,call:&Self::Context<'turn,'source>)->Option<OriginalSourceTurnIdentity> where 'source:'turn{call.source}
    fn receive<'reply,'turn,'source>(&mut self,call:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'reply,Self::Output,Self::Failure>,ValueError> where 'source:'turn{Self::forward(call,effect,reply,false)}
    fn recover<'reply,'turn,'source>(&mut self,call:&mut Self::Context<'turn,'source>,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'reply,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'reply,Self::Output,Self::Failure>,ValueError> where 'source:'turn{Self::forward(call,effect,reply,true)}
}
struct Driver{frame:NativeReceivingEffect<OriginalRetirementFailure>,authority:OriginalEffectAuthority<Producer>,work:u64}
impl Default for Driver{fn default()->Self{Self{frame:NativeReceivingEffect::default(),authority:OriginalEffectAuthority::new(Producer),work:0}}}
impl Driver{
    fn advance(&mut self,bank:&mut Bank,native:&mut NativeDecodeControl<'_>,owner:&mut Owner,mutation:RetainedCloneRef<'_,XlsxMutation>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:Option<RetainedCloneRef<'_,XlsxDiff>>,factory:&Factory,phase:Phase)->Result<NativeReceivingEffectPoll<OriginalRetirementFailure>,ValueError>{
        let pending=self.frame.has_pending_recovery();
        let context=RetainedMutationCloseContext{mutations:factory};
        let demand=if pending{self.frame.pending_demand().ok_or_else(||ValueError::invariant("pending replacement lost demand"))?}else{match phase{
            Phase::Decision=>owner.decision_demand(mutation,snapshot,BODY,WORK)?,
            Phase::Inverse=>owner.inverse_demand(mutation,snapshot,diff.ok_or_else(||ValueError::invariant("test diff missing"))?,BODY,WORK)?,
            Phase::Close=>owner.close_demand(context,BODY)?,
        }};
        if !pending{self.work=match phase{
            Phase::Decision=>owner.decision_work_demand(mutation,snapshot,BODY,WORK)?,
            Phase::Inverse=>owner.inverse_work_demand(mutation,snapshot,diff.ok_or_else(||ValueError::invariant("test diff missing"))?,BODY,WORK)?,
            Phase::Close=>owner.close_work_demand(context,BODY)?,
        };}
        let work=self.work;
        bank.run(native,|control|control.receive_original_effect(demand,work,&mut self.frame,&mut self.authority,|control,effect,producer,action|{
            let source=effect.work_source_turn();
            producer.drive(&mut Call{owner,mutation,snapshot,diff,factory,control,source,phase,body:BODY,maximum:work},effect,action)
        }))
    }
    fn finish(self){assert!(!self.frame.has_pending_recovery());if self.authority.into_producer().is_err(){panic!("native producer still owns a reply")}}
}
fn paid<T>(bank:&mut Bank,native:&mut NativeDecodeControl<'_>,demand:RetirementDemand,work:u64,mut f:impl FnMut(&mut RetainedAllocationEffect<'_>)->Result<T,ValueError>)->T{
    let mut frame=NativeReceivingEffect::<ValueError>::default();let mut result=None;
    for _ in 0..TURNS{
        let poll=bank.run(native,|control|control.receive_effect(demand,work,&mut frame,|_,effect|{
            let before=effect.performed_work();let value=f(effect);match value{Ok(value)=>{result=Some(value);RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})),work:effect.performed_work()-before}},Err(error)=>RetainedWorkOutcome{result:Err(error),work:effect.performed_work()-before}}
        })).unwrap();
        if let Some(_)=poll_ok(poll){return result.expect("paid value");}
    }panic!("paid transfer did not complete")
}
fn document(cell:&str)->semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument{
    xml_document_from_text(&format!("<worksheet xmlns=\"{SML_NS}\"><sheetData><row r=\"1\">{cell}</row></sheetData></worksheet>")).unwrap()
}
fn cell_node(cell:&str)->XmlNode{
    let Some(XmlNode::Element{children,..})=document(cell).root else{panic!("root")};
    let XmlNode::Element{children,..}=&children[0]else{panic!("sheetData")};
    let XmlNode::Element{children,..}=&children[0]else{panic!("row")};children[0].clone()
}
fn run(authored:bool,unchanged:bool,retain_rows:bool,shared:bool,old_shared:bool){
    let mut snapshot=build_minimal_xlsx(XlsxWorkbook{ date_1904: false,sheets:vec![XlsxSheet{name:"Sheet1".into(),cells:Vec::new()}],shared_strings:if shared||old_shared{vec!["Hello".into()]}else{Vec::new()}});
    let path=snapshot.worksheet_part_paths().into_iter().next().unwrap();
    let old=if old_shared{"<c r=\"A1\" t=\"s\"><v>0</v></c>"}else{"<c r=\"A1\"><v>7</v></c>"};let new=if unchanged{old}else if shared{"<c r=\"A1\" t=\"s\"><v>0</v></c>"}else{"<c r=\"A1\"><v>9</v></c>"};
    snapshot.xml_part_mut(&path).unwrap().document=document(old);
    let address=xlsx_cell_address(&snapshot,"Sheet1",1,0).unwrap();
    let mut expected=snapshot.clone();expected.xml_part_mut(&path).unwrap().document=document(new);
    let expected_revision=xlsx_cell_address(&expected,"Sheet1",1,0).unwrap().revision;
    if shared{assert_eq!(expected_revision,"0ef1740908331605");}
    let mutation=XlsxMutation::SetCell(SetCell{address,value:if shared{XlsxCellValue::SharedString(0)}else{XlsxCellValue::Number(if unchanged{7.0}else{9.0})},node:authored.then(||cell_node(new))});
    let original=FixtureSource::from_owner(snapshot);let mutation=FixtureSource::from_owner(mutation);
    let factory:Factory=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<XlsxMutation>::default());
    let stock=serde_json::json!({"items":10000000u64,"itemsPerGrant":64,"copyBytes":1u64<<30,"capacityBytes":1u64<<30,"releaseBytes":1u64<<30,"depth":256,"fuel":1u64<<36});
    let mut bank=Bank::from_stock(&stock,false);let mut observer=|_|true;let mut recipient=NativeDecodeRetirementRecipient::new();
    let mut native=NativeDecodeControl::new(1<<24,&mut observer);native.install_retirement_recipient(&mut recipient).unwrap();
    let birth=RetirementDemand{copy_bytes:size_of::<Owner>(),depth:1,..Default::default()};
    let mut owner=paid(&mut bank,&mut native,birth,Owner::birth_work().unwrap(),|effect|{
        if !effect.performed(Owner::birth_work()?)?{return Err(ValueError::invariant("owner birth lacks Work"));}Ok(Owner::new())
    });
    let mut driver=Driver::default();let mut decision=false;
    for _ in 0..TURNS{if let Some(step)=poll_ok(driver.advance(&mut bank,&mut native,&mut owner,mutation.borrow(),original.borrow(),None,&factory,Phase::Decision).unwrap()){if matches!(step,RetainedCloneStep::Complete(_)){decision=true;break;}}}
    assert!(decision,"replacement decision did not settle");
    let transfer=RetirementDemand{copy_bytes:2*size_of::<RetainedMutationDecision<XlsxDiff>>(),depth:1,..Default::default()};
    let decision=paid(&mut bank,&mut native,transfer,1,|effect|{if !effect.performed(1)?{return Err(ValueError::invariant("decision transfer lacks Work"));}Ok(owner.take_decision())});
    let diff=match decision{RetainedMutationDecision::Admitted(diff,messages)=>{assert!(messages.is_empty());diff},_=>panic!("replacement refused")};
    assert_eq!(diff.opc.is_none()&&diff.xml_parts.is_none(),unchanged);
    let diff=FixtureSource::from_owner(diff);let mut ready=false;
    for _ in 0..TURNS{if let Some(step)=poll_ok(driver.advance(&mut bank,&mut native,&mut owner,mutation.borrow(),original.borrow(),Some(diff.borrow()),&factory,Phase::Inverse).unwrap()){if matches!(step,RetainedCloneStep::Complete(_)){ready=true;break;}}}
    assert!(ready,"replacement inverse did not settle");
    if !retain_rows{
        let demand=RetirementDemand{copy_bytes:2*size_of::<Vec<XlsxMutation>>(),depth:1,..Default::default()};
        let rows=paid(&mut bank,&mut native,demand,1,|effect|{if !effect.performed(1)?{return Err(ValueError::invariant("inverse transfer lacks Work"));}Ok(owner.take_inverse())});
        if unchanged{assert!(rows.is_empty());}else{
            let [XlsxMutation::SetCell(inverse)]=rows.as_slice()else{panic!("one SetCell inverse")};
            if old_shared{assert_eq!(inverse.value,XlsxCellValue::SharedString(0));}else{assert!(matches!(inverse.value,XlsxCellValue::Number(value) if value==7.0));}assert_eq!(inverse.node.as_ref(),Some(&cell_node(old)));assert_eq!(inverse.address.revision,expected_revision);
        }
        let mut rows=Some(rows);retire(&mut bank,&mut native,&mut rows);
    }
    let close_demand=owner.begin_close_demand();
    paid(&mut bank,&mut native,close_demand,owner.begin_close_work_demand(),|effect|owner.begin_close_paid(effect).result);
    for _ in 0..TURNS{
        if owner.terminal_is_empty()&&!driver.frame.has_pending_recovery(){driver.finish();return;}
        if !driver.frame.has_pending_recovery()&&owner.requires_original_birth(){
            let poll=bank.run(&mut native,|control|control.with_retirement::<_,ValueError>(wide(),|retirement|retirement.with_original_close(|loan|Ok(owner.close_original_birth_step(loan,wide()))))).unwrap();birth_ok(poll);continue;
        }
        let _=poll_ok(driver.advance(&mut bank,&mut native,&mut owner,mutation.borrow(),original.borrow(),Some(diff.borrow()),&factory,Phase::Close).unwrap());
    }
    panic!("replacement close did not finish")
}
#[test]fn authored_change_returns_exact_original(){run(true,false,false,false,false)}
#[test]fn reconstructed_change_returns_exact_original(){run(false,false,false,false,false)}
#[test]fn authored_noop_has_empty_inverse(){run(true,true,false,false,false)}
#[test]fn reconstructed_noop_has_empty_inverse(){run(false,true,false,false,false)}
#[test]fn unclaimed_inverse_uses_original_factory(){run(false,false,true,false,false)}

#[test]fn authored_shared_string_revision_matches_independent_xml(){run(true,false,false,true,false)}

#[test]fn authored_shared_original_restores_exact_index_and_xml(){run(true,false,false,false,true)}
#[test]fn reconstructed_shared_original_restores_exact_index_and_xml(){run(false,false,false,false,true)}
#[test]fn unclaimed_shared_inverse_uses_original_factory(){run(false,false,true,false,true)}
#[test]fn routed_preparation_fits_original_body(){
    use semio_s_artifact_stdio_xlsx_base_retained_store::RoutedXlsxPreparation;
    assert!(size_of::<RoutedXlsxPreparation<XlsxMutation>>()<=BODY,"routed preparation exceeds the original Body budget");
}
