//! ✅️ Bounded borrowed ACK envelope and field preflight, without materializing a message.
use super::BackboneMessage;
use semio_framework_dsl_record::{BorrowedDslVariants,BorrowedShape};
use semio_os_pack::record::text_list_witness::{BorrowedSymbolTableCursor,BorrowedTextListCursor,BorrowedTextListInterningProof,InterningProofStep,SymbolTableStep,TextListStep};

/// ⏱️ One bounded preflight step; its caller must fund each progress step.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AckPreflightStep{Progress,Complete}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase{Format,Ordinal,Symbols,FieldCount,FieldId,List,Interning,Done,Fault}

/// 🧵️ Checks one exact ACK wire without materialization; its caller must fund every step.
pub struct BorrowedAckPreflight<'a>{
 source:&'a[u8],position:usize,phase:Phase,ordinal:u64,field:u64,max_symbols:u64,max_items:u64,max_text:u64,
 value:u64,shift:u32,digits:u8,symbol_start:usize,symbol_end:usize,list_start:usize,
 symbols:Option<BorrowedSymbolTableCursor<'a>>,list:Option<BorrowedTextListCursor<'a>>,interning:Option<BorrowedTextListInterningProof<'a>>,
}

impl<'a> BorrowedAckPreflight<'a>{
 /// 🎟️ Binds the generated ACK identity and schema to an immutable, bounded message.
 pub fn new(source:&'a[u8],max_symbols:u64,max_items:u64,max_text:u64)->Result<Self,&'static str>{
  if source.len()>super::BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES{return Err("ACK exceeds transport limit");}
  let ack=BackboneMessage::Ack{op_ids:Vec::new()};
  let (_,ordinal,spec)=ack.projected_borrowed_variant_identity();
  if spec.fields.len()!=1{return Err("ACK schema is not a single field");}
  let field=&spec.fields[0];
  if field.optional || field.flatten || !matches!(field.shape,BorrowedShape::List(inner) if matches!(inner(),BorrowedShape::Text)){
   return Err("ACK schema is not a required text list");
  }
  Ok(Self{source,position:0,phase:Phase::Format,ordinal:ordinal as u64,field:u64::from(field.id),max_symbols,max_items,max_text,value:0,shift:0,digits:0,symbol_start:0,symbol_end:0,list_start:0,symbols:None,list:None,interning:None})
 }

 fn byte(&mut self)->Result<u8,&'static str>{
  let b=*self.source.get(self.position).ok_or("ACK truncated")?;self.position+=1;Ok(b)
 }

 fn number(&mut self,b:u8)->Result<Option<u64>,&'static str>{
  let part=u64::from(b&127);
  if self.digits==9 && (b&128!=0||part>1){return Err("ACK varint overflow");}
  self.value|=part<<self.shift;self.digits+=1;
  if b&128!=0{self.shift+=7;return Ok(None);}
  if self.digits>1&&part==0{return Err("ACK varint is not minimal");}
  let n=self.value;self.value=0;self.shift=0;self.digits=0;Ok(Some(n))
 }

 /// 📍️ Returns the consumed byte offset, including nested cursor progress.
 pub fn position(&self)->usize{self.position}

 /// 🪜️ Performs at most one bounded substep; zero work preserves state.
 pub fn advance(&mut self,maximum_work:u64)->Result<AckPreflightStep,&'static str>{
  if self.phase==Phase::Fault{return Err("ACK preflight remains faulted");}
  if maximum_work==0{return Ok(AckPreflightStep::Progress);}
  let result=(||{
   match self.phase{
    Phase::Format=>{if self.byte()?!=semio_os_dsl::variants_binary::OP_BINARY_FORMAT{return Err("ACK format changed");}self.phase=Phase::Ordinal;},
    Phase::Ordinal=>{let b=self.byte()?;if let Some(n)=self.number(b)?{
     if n!=self.ordinal{return Err("operation is not ACK");}
     self.symbol_start=self.position;
     self.symbols=Some(BorrowedSymbolTableCursor::new_prefix(self.source,(self.position,self.source.len()),self.max_symbols,self.max_text)?);
     self.phase=Phase::Symbols;
    }},
    Phase::Symbols=>{
     let cursor=self.symbols.as_mut().unwrap();let step=cursor.advance(1)?;self.position=cursor.position();
     if step==SymbolTableStep::Complete{self.symbol_end=self.position;self.phase=Phase::FieldCount;}
    },
    Phase::FieldCount=>{let b=self.byte()?;if let Some(n)=self.number(b)?{if n!=1{return Err("ACK field count changed");}self.phase=Phase::FieldId;}},
    Phase::FieldId=>{let b=self.byte()?;if let Some(n)=self.number(b)?{
     if n!=self.field{return Err("ACK field identity changed");}
     let symbols=self.symbols.as_ref().and_then(|c|c.count()).ok_or("ACK symbol count unavailable")?;
     self.list_start=self.position;self.list=Some(BorrowedTextListCursor::new(self.source,(self.position,self.source.len()),symbols,self.max_items,self.max_text)?);self.phase=Phase::List;
    }},
    Phase::List=>{
     let cursor=self.list.as_mut().unwrap();let step=cursor.advance(1)?;self.position=cursor.position();
     if step==TextListStep::Complete{
      self.interning=Some(BorrowedTextListInterningProof::new(self.source,(self.symbol_start,self.symbol_end),(self.list_start,self.source.len()),self.max_symbols,self.max_items,self.max_text)?);self.phase=Phase::Interning;
     }
    },
    Phase::Interning=>if self.interning.as_mut().unwrap().advance(1)?==InterningProofStep::Complete{self.phase=Phase::Done;},
    Phase::Done=>return Ok(AckPreflightStep::Complete),
    Phase::Fault=>unreachable!(),
   }
   Ok(AckPreflightStep::Progress)
  })();
  if result.is_err(){self.phase=Phase::Fault;}result
 }
}


/// 🪙️ Keeps one borrowed ACK bound to its initiating Original Work issuer and scope.
pub struct FundedAckPreflight<'a>{
 cursor:BorrowedAckPreflight<'a>,binding:semio_framework_value::retained_clone::OriginalWorkBindingIdentity,
}

impl<'a> FundedAckPreflight<'a>{
 /// 🎟️ Admits the cursor under one recorded Original Work unit, preserving source custody on refusal.
 pub fn admit(source:&'a[u8],max_symbols:u64,max_items:u64,max_text:u64,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<Self>,semio_framework_value::ValueError>{
  if effect.remaining_work_units()?<1{return Ok(None);}
  if !effect.performed(1)?{return Err(semio_framework_value::ValueError::invariant("ACK admission exceeded original Work"));}
  let cursor=BorrowedAckPreflight::new(source,max_symbols,max_items,max_text).map_err(|detail|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,detail))?;
  Ok(Some(Self{cursor,binding:semio_framework_value::retained_clone::OriginalWorkBindingIdentity::from_effect(effect)}))
 }

 /// 📍️ Borrows the consumed offset without advancing the proof.
 pub fn position(&self)->usize{self.cursor.position()}

 /// 🪜️ Advances only under the same Original Work binding and one recorded unit.
 pub fn advance(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<AckPreflightStep>,semio_framework_value::ValueError>{
  if !self.binding.matches_effect(effect){return Err(semio_framework_value::ValueError::invariant("ACK preflight Original Work binding changed"));}
  if effect.remaining_work_units()?<1{return Ok(None);}
  if !effect.performed(1)?{return Err(semio_framework_value::ValueError::invariant("ACK preflight exceeded original Work"));}
  self.cursor.advance(1).map(Some).map_err(|detail|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,detail))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_os_spr::OpBinary;

 fn accepts(bytes:&[u8])->bool{
  let mut cursor=BorrowedAckPreflight::new(bytes,100,100,4096).unwrap();
  for _ in 0..10000{
   let pos=cursor.position();assert_eq!(cursor.advance(0).unwrap(),AckPreflightStep::Progress);assert_eq!(cursor.position(),pos);
   match cursor.advance(1){Ok(AckPreflightStep::Complete)=>return true,Ok(AckPreflightStep::Progress)=>{},Err(_)=>return false}
  }
  panic!("preflight failed to terminate")
 }

 #[test]
 fn actual_ack_writer_and_envelope_refusals(){
  for ids in [vec![],vec!["alpha".to_owned(),"beta".to_owned()],vec!["x".repeat(129)],vec!["x".repeat(129),"x".repeat(129)],vec!["x".repeat(129),"y".repeat(129)]]{
   let wire=BackboneMessage::Ack{op_ids:ids}.encode_op().unwrap();
   assert!(accepts(&wire));
   let mut trailing=wire.clone();trailing.push(0);assert!(!accepts(&trailing));
   let mut format=wire.clone();format[0]^=1;assert!(!accepts(&format));
   let wrong=BackboneMessage::Retract{mutation_ids:vec![]}.encode_op().unwrap();assert!(!accepts(&wrong));
   for end in 0..wire.len(){assert!(!accepts(&wire[..end]));}
  }
  let mut wire=BackboneMessage::Ack{op_ids:vec![]}.encode_op().unwrap();
  let n=wire.len();wire[n-4]=2;assert!(!accepts(&wire));
  let mut wire=BackboneMessage::Ack{op_ids:vec![]}.encode_op().unwrap();
  let n=wire.len();wire[n-3]=127;assert!(!accepts(&wire));
 }

 #[test]
 fn real_writer_mutations_fail_interning(){
  fn list_offsets(wire:&[u8])->(usize,usize){
   let mut reader=semio_os_pack::ByteReader::new(wire);
   reader.read_u8().unwrap();reader.read_varint_u64().unwrap();
   let symbols=reader.read_varint_u64().unwrap();
   for _ in 0..symbols{let n=reader.read_varint_u64().unwrap() as usize;reader.read_bytes(n).unwrap();}
   assert_eq!(reader.read_varint_u64().unwrap(),1);reader.read_varint_u64().unwrap();
   reader.read_u8().unwrap();let count_at=reader.position();assert_eq!(reader.read_varint_u64().unwrap(),1);
   (count_at,reader.position())
  }
  let mut duplicated=BackboneMessage::Ack{op_ids:vec!["x".repeat(129)]}.encode_op().unwrap();
  let (count,item)=list_offsets(&duplicated);let copy=duplicated[item..].to_vec();
  duplicated[count]=2;duplicated.extend_from_slice(&copy);assert!(!accepts(&duplicated));
  let mut unused=BackboneMessage::Ack{op_ids:vec!["alpha".into()]}.encode_op().unwrap();
  let (count,item)=list_offsets(&unused);unused[count]=0;unused.truncate(item);assert!(!accepts(&unused));
 }


 #[test]
 fn funded_preflight_uses_only_bound_original_effect_and_resumes(){
  use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
  let grant=RetainedCloneGrant{maximum_items:0,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:0};
  let wire=BackboneMessage::Ack{op_ids:vec!["alpha".into()]}.encode_op().unwrap();
  let mut owner=AuthoringWallet::new(grant,10000);
  let denied=owner.run(grant,0,|effect|FundedAckPreflight::admit(&wire,100,100,4096,effect)).unwrap().unwrap();
  assert!(denied.output.unwrap().is_none());assert_eq!(denied.performed,0);
  let birth=owner.run(grant,1,|effect|FundedAckPreflight::admit(&wire,100,100,4096,effect)).unwrap().unwrap();
  assert_eq!(birth.performed,1);
  let mut preflight=birth.output.unwrap().unwrap();
  let mut other=AuthoringWallet::new(grant,10);
  let wrong=other.run(grant,1,|effect|preflight.advance(effect)).unwrap().unwrap();
  assert!(wrong.output.is_err());assert_eq!(wrong.performed,0);
  for _ in 0..10000{
   let before=preflight.position();
   let denied=owner.run(grant,0,|effect|preflight.advance(effect)).unwrap().unwrap();
   assert!(denied.output.unwrap().is_none());assert_eq!(denied.performed,0);assert_eq!(preflight.position(),before);
   let step=owner.run(grant,1,|effect|preflight.advance(effect)).unwrap().unwrap();
   assert_eq!(step.performed,1);
   if step.output.unwrap()==Some(AckPreflightStep::Complete){return;}
  }
  panic!("funded ACK preflight did not terminate");
 }

}
