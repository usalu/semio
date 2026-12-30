from pathlib import Path
import subprocess
ticket=Path(__file__).parent
p=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📚️workbook-source/workbook-source.rs');s=p.read_text();fragment=s[s.index('#[derive(Clone,Copy)]\nenum WorkbookProof'):s.index('/// 🔐 Identifies a held authored entry')]
pre=r'''
use std::{cell::Cell,sync::Arc};#[derive(Debug)]struct ValueError;impl ValueError{fn invariant(_:&'static str)->Self{Self}}
#[derive(Clone,Copy,PartialEq,Eq)]struct OriginalSourceBinding(u64);impl OriginalSourceBinding{fn matches(self,c:&StepContext<'_>)->bool{self.0==c.issuer}}
struct StepContext<'a>{issuer:u64,retirement:bool,_p:std::marker::PhantomData<&'a ()>}impl StepContext<'_>{fn original_retirement_active(&self)->bool{self.retirement}}
struct XlsxSnapshot;struct OriginalWorksheetRead{live:Cell<bool>,issuer:u64,owner:Arc<XlsxSnapshot>}impl OriginalWorksheetRead{fn matches_turn(&self,c:&StepContext<'_>)->bool{self.issuer==c.issuer}fn matches(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>)->bool{self.live.get()&&g==1&&r==[2;32]&&Arc::ptr_eq(&self.owner,o)}fn scratch_issuer(&self,c:&StepContext<'_>)->Result<(),ValueError>{if self.issuer!=c.issuer||(!self.live.get()&&!c.retirement){Err(ValueError)}else{Ok(())}}}
struct InsertionRevisionOutput<'a>{read:&'a OriginalWorksheetRead}impl<'a> InsertionRevisionOutput<'a>{fn authenticated_read(&self,g:u64,r:[u8;32],o:&Arc<XlsxSnapshot>,c:&StepContext<'_>)->Result<&OriginalWorksheetRead,ValueError>{if !self.read.matches(g,r,o)||!self.read.matches_turn(c){return Err(ValueError)}Ok(self.read)}fn retirement_read(&self,c:&StepContext<'_>)->Result<(),ValueError>{if !c.retirement{return Err(ValueError)}self.read.scratch_issuer(c)}}
'''
# Erase the mock lifetime, matching the concrete production proof type.
pre=pre.replace("struct InsertionRevisionOutput<'a>{read:&'a OriginalWorksheetRead}","struct InsertionRevisionOutput{read:OriginalWorksheetRead}").replace("impl<'a> InsertionRevisionOutput<'a>","impl InsertionRevisionOutput").replace('Ok(self.read)','Ok(&self.read)')
tests=r'''
#[test]fn original_and_insertion_authorities_do_not_cross(){let root=Arc::new(XlsxSnapshot);let read=OriginalWorksheetRead{live:Cell::new(true),issuer:1,owner:root.clone()};let foreign=OriginalWorksheetRead{live:Cell::new(true),issuer:1,owner:root.clone()};let proof=InsertionRevisionOutput{read:OriginalWorksheetRead{live:Cell::new(true),issuer:1,owner:root.clone()}};let original=WorkbookProof::Original{read:&read,binding:OriginalSourceBinding(1)};let other=WorkbookProof::Original{read:&foreign,binding:OriginalSourceBinding(1)};let insertion=WorkbookProof::Insertion(&proof);let mut cx=StepContext{issuer:1,retirement:false,_p:std::marker::PhantomData};assert!(original.same(original));assert!(!original.same(other));assert!(!original.same(insertion));assert!(original.authenticated_read(1,[2;32],&root,&cx).is_ok());assert!(insertion.authenticated_read(1,[2;32],&root,&cx).is_ok());cx.issuer=2;assert!(original.authenticated_read(1,[2;32],&root,&cx).is_err());cx.issuer=1;read.live.set(false);assert!(original.authenticated_read(1,[2;32],&root,&cx).is_err());assert!(original.retirement_read(&cx).is_err());cx.retirement=true;assert!(original.retirement_read(&cx).is_ok());}
'''
out=ticket/'🗑️generated/workbook-proof-native';r=subprocess.run(['rustc','--crate-name','workbook_proof','--edition','2021','--test','-','-o',str(out)],input=pre+fragment+tests,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);raise SystemExit(r.returncode)
