"""🧪 Exercise actual nested payout retry routing with shaped native receipts."""
from pathlib import Path
import re, shutil, subprocess, tempfile
root=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🪡️worksheet-edit')
s=(root/'capture-metadata.rs').read_text()
def extract(name):
 start=re.search(r'pub fn '+re.escape(name)+r'(?=[(<])',s).start();opening=s.index('{',start);depth=1;end=opening+1
 while depth:
  if s[end]=='{':depth+=1
  elif s[end]=='}':depth-=1
  end+=1
 return s[start:end]
methods='\n'.join(extract(n) for n in ('retry_completion_demand','retry_completion','retry_again','rotate_retry_demand','rotate_retry','publish_retry','promote_retry_demand','promote_retry','published_payout_refusal')).replace("OriginalConstructionLoan<'_>",'OriginalConstructionLoan').replace("OriginalWorkBorrow<'_>",'OriginalWorkBorrow')
header=r"""
use std::mem::size_of;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct Turn(u8);
#[derive(Clone,Copy)]struct Binding(u8);impl Binding{fn work(self)->Self{self}fn matches_effect(self,e:&Effect)->bool{self.0==e.turn.0}}
#[derive(Clone,Copy,Default)]struct RetirementDemand{copy_bytes:usize,depth:usize}
#[derive(Clone,Copy,Default)]struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
#[derive(Debug)]struct ValueError;fn fault()->ValueError{ValueError}
struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}
struct Effect{turn:Turn,grant:bool,remaining:u64,done:u128}type RetainedAllocationEffect<'a>=Effect;
impl Effect{fn work_source_turn(&self)->Option<Turn>{Some(self.turn)}fn performed_work(&self)->u128{self.done}fn grant(&self)->bool{self.grant}fn remaining_work_units(&self)->Result<u64,ValueError>{Ok(self.remaining)}fn performed(&mut self,n:u64)->Result<bool,ValueError>{if self.remaining<n{return Ok(false)}self.remaining-=n;self.done+=n as u128;Ok(true)}}fn retained_clone_grant_admits(g:bool,_:RetirementDemand)->bool{g}
struct OriginalConstructionCompletion{id:u8,payout:u8,published:bool,refused:bool}impl OriginalConstructionCompletion{fn restage_demand()->RetirementDemand{RetirementDemand{copy_bytes:3,depth:1}}fn is_published(&self)->bool{self.published}}
struct OriginalConstructionAction{id:u8,issuer:u8};struct Witness{id:u8,issuer:u8}
struct OriginalWorkBorrow;struct OriginalWorkActionProof;
struct OriginalConstructionLoan{issuer:u8}impl OriginalConstructionLoan{
 fn witness(&self,p:&OriginalConstructionAction)->Result<Witness,ValueError>{if p.issuer!=self.issuer{return Err(ValueError)}Ok(Witness{id:p.id,issuer:p.issuer})}
 fn restage_completion(&self,slot:&mut Option<OriginalConstructionCompletion>,out:&mut Option<OriginalConstructionCompletion>,refusal:&OriginalConstructionCompletion,w:&Witness,e:&mut Effect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{if slot.as_ref().is_none_or(|o|o.published||o.payout!=refusal.id)||out.is_some()||!refusal.published||!refusal.refused||w.issuer!=self.issuer||e.turn.0!=self.issuer{return RetainedWorkOutcome{result:Err(ValueError),work:0}}if !e.grant||e.remaining<1{return RetainedWorkOutcome{result:Ok(None),work:0}}e.performed(1).unwrap();let mut original=slot.take().unwrap();original.payout=w.id;*out=Some(original);RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:3})),work:1}}
 fn publish_completion(&self,c:&mut OriginalConstructionCompletion,p:&mut OriginalConstructionAction,_:&OriginalWorkBorrow,_:&OriginalWorkActionProof)->Result<bool,ValueError>{if c.payout!=p.id||p.issuer!=self.issuer{return Err(ValueError)}c.published=true;Ok(true)}
}
struct WorksheetCaptureMetadataAction{source:Option<Turn>,binding:Option<Binding>,completion:Option<OriginalConstructionCompletion>,payout_refusal:Option<OriginalConstructionCompletion>,retry:Option<OriginalConstructionCompletion>,retry_next:Option<OriginalConstructionCompletion>}
impl WorksheetCaptureMetadataAction{
"""
main=r"""
}
fn e(issuer:u8,grant:bool)->Effect{Effect{turn:Turn(issuer),grant,remaining:5,done:0}}
fn main(){let loan=OriginalConstructionLoan{issuer:1};let payout=OriginalConstructionAction{id:20,issuer:1};let mut owner=WorksheetCaptureMetadataAction{source:Some(Turn(1)),binding:Some(Binding(1)),completion:Some(OriginalConstructionCompletion{id:42,payout:10,published:false,refused:false}),payout_refusal:Some(OriginalConstructionCompletion{id:10,payout:11,published:true,refused:true}),retry:None,retry_next:None};
 assert!(owner.retry_completion(&loan,&payout,&mut e(2,true)).result.is_err());assert!(owner.completion.is_some());let wrong=OriginalConstructionAction{id:20,issuer:2};assert!(owner.retry_completion(&loan,&wrong,&mut e(1,true)).result.is_err());assert!(owner.retry_completion(&loan,&payout,&mut e(1,false)).result.unwrap().is_none());owner.retry_completion(&loan,&payout,&mut e(1,true)).result.unwrap().unwrap();assert_eq!(owner.retry.as_ref().unwrap().id,42);
 let wrong_refusal=OriginalConstructionCompletion{id:99,payout:0,published:true,refused:true};let nested=OriginalConstructionAction{id:30,issuer:1};assert!(owner.retry_again(&loan,&wrong_refusal,&nested,&mut e(1,true)).result.is_err());assert_eq!(owner.retry.as_ref().unwrap().id,42);let refusal=OriginalConstructionCompletion{id:20,payout:21,published:true,refused:true};owner.retry_again(&loan,&refusal,&nested,&mut e(1,true)).result.unwrap().unwrap();assert!(owner.retry.is_none()&&owner.retry_next.is_some());assert!(owner.rotate_retry(&mut e(2,true)).result.is_err());owner.rotate_retry(&mut e(1,true)).result.unwrap().unwrap();let mut paid=OriginalConstructionAction{id:30,issuer:1};owner.publish_retry(&loan,&mut paid,&OriginalWorkBorrow,&OriginalWorkActionProof).unwrap();owner.promote_retry(&mut e(1,true)).result.unwrap().unwrap();assert_eq!(owner.completion.as_ref().unwrap().id,42);assert!(owner.published_payout_refusal().is_some());println!("actual indexed retry routing preserved original across nested published refusal; wrong source, issuer, grant and refusal were denied with shaped native receipts");}
"""
header=header.replace('struct OriginalConstructionAction{id:u8,issuer:u8};','struct OriginalConstructionAction{id:u8,issuer:u8}')
with tempfile.TemporaryDirectory(dir=Path(__file__).parent/'🗑️generated') as d:
 d=Path(d);src=d/'retry.rs';src.write_text(header+methods+main)
 subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'retry')],check=True,timeout=30)
 subprocess.run([str(d/'retry')],check=True,timeout=10)
