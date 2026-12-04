"""🧪 Exercise actual indexed close quote selection against independently configured children."""
from pathlib import Path
import subprocess,tempfile
ticket=Path(__file__).parent
s=Path('🧰️framework/🔨️modules/🌱️value/📋️list/🔺️edit/🚚️commit/🦀️.rs').read_text()
a=s.index(' pub fn advance_pending(&self)');b=s.index(' /// 📬️ Records one ordinary close',a);methods=s[a:b]
code=r"""
#![allow(dead_code)]
use std::marker::PhantomData;
#[derive(Debug)]struct ValueError;fn invalid()->ValueError{ValueError}
#[derive(Debug,Default,PartialEq,Eq)]struct RetirementDemand{copy_bytes:usize,depth:usize}
trait RetainedClone{}struct X;impl RetainedClone for X{}
struct Field{empty:bool,started:bool}impl Field{fn terminal_is_empty(&self)->bool{self.empty}fn close_started(&self)->bool{self.started}fn begin_close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:11,depth:1})}fn begin_close_work_demand(&self)->Result<u64,ValueError>{Ok(12)}fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(14)}}
fn retained_clone_close_demands<T>(_:&Field,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:13,depth:1})}
struct Retirement{empty:bool}impl Retirement{fn is_empty(&self)->bool{self.empty}fn next_owner_demands<T>(&self,present:bool,_:&Option<()>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:if present{21}else{22},depth:1})}fn next_owner_work<T>(&self,present:bool,_:&Option<()>,_:usize)->Result<u64,ValueError>{Ok(if present{31}else{32})}}
struct Original{empty:bool,started:bool}impl Original{fn terminal_is_empty(&self)->bool{self.empty}fn close_started(&self)->bool{self.started}fn begin_close_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:41,depth:1}}fn begin_close_work_demand(&self)->u64{42}fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:43,depth:1})}fn next_computational_work(&self,_:usize)->Result<u64,ValueError>{Ok(44)}}
struct Owner<T>{closing:bool,field:Field,retirement:Retirement,pending:Option<T>,output:Option<Vec<T>>,original:Option<Original>,advance_route:Option<u8>,copy_reply:Option<u8>,close_route:Option<u8>,p:PhantomData<T>}
impl<T:RetainedClone> Owner<T>{fn nested(mut d:RetirementDemand)->Result<RetirementDemand,ValueError>{d.depth+=1;Ok(d)}fn scalar()->RetirementDemand{RetirementDemand{copy_bytes:0,depth:1}}
METHODS
}
fn main(){let mut o=Owner::<X>{closing:false,field:Field{empty:true,started:false},retirement:Retirement{empty:true},pending:None,output:None,original:Some(Original{empty:false,started:false}),advance_route:None,copy_reply:None,close_route:None,p:PhantomData};o.begin_close();assert_eq!(o.close_demand(80).unwrap().copy_bytes,41);assert_eq!(o.close_work_demand(80).unwrap(),42);o.original.as_mut().unwrap().started=true;assert_eq!(o.close_demand(80).unwrap().copy_bytes,43);assert_eq!(o.close_work_demand(80).unwrap(),44);o.original.as_mut().unwrap().empty=true;assert_eq!(o.close_work_demand(80).unwrap(),1);o.original=None;assert_eq!(o.close_work_demand(80).unwrap(),0);o.field.empty=false;assert_eq!(o.close_work_demand(80).unwrap(),12);o.field.started=true;assert_eq!(o.close_work_demand(80).unwrap(),14);o.field.empty=true;o.pending=Some(X);assert_eq!(o.close_work_demand(80).unwrap(),31);o.pending=None;o.retirement.empty=false;assert_eq!(o.close_work_demand(80).unwrap(),32);o.retirement.empty=true;o.output=Some(vec![]);assert_eq!(o.close_work_demand(80).unwrap(),31);o.advance_route=Some(1);assert!(o.advance_pending());assert!(o.close_work_demand(80).is_err());o.advance_route=None;o.copy_reply=Some(1);assert!(o.advance_pending());assert!(o.close_demand(80).is_err());o.copy_reply=None;o.close_route=Some(1);assert!(o.close_work_demand(80).is_err());}
""".replace('METHODS',methods)
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
 p=Path(d)/'law.rs';p.write_text(code);subprocess.run(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc','--edition=2021','-A','warnings',str(p),'-o',str(Path(d)/'law')],check=True,timeout=30);subprocess.run([str(Path(d)/'law')],check=True,timeout=10)
print('actual indexed close quotes select exact shaped child and reject pending routes')
