"""🧪 Actual retained removal inverse orchestration through paid cuts."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-remove-upper.py'));s=prior['s']
source=next(Path('✏️s').rglob('↩️retained-inverse/remove-inverse-preparation.rs')).read_text().replace('//!','//',1)
source=source.replace('semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{XlsxCellAddress, XlsxCellVacancyAddress}','crate::{XlsxCellAddress,XlsxCellVacancyAddress}')
source=source.replace('semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{snapshot::XlsxCellValue, vocabulary::revision::RevisionTreeFrame}','crate::{XlsxCellValue, RevisionTreeFrame}')
s=s.replace('pub use probe::{NumericRemovalRevision,NumericRemovalSources};','pub use probe::{NumericRemovalRevision,NumericRemovalSources,NumericRemovalRevisionStep};')
s=s.replace('use probe::NumericRemovalRevisionStep;','')
marker='fn exercise(revision:&NumericRemovalRevision'
extra=r"""
fn whole(proof:&NumericRemoveProof,binding:&NumericRemovalDiffBinding,sources:NumericRemovalSources<'_,'_,'_,'_,RemoveCell>,digest:u64,typed:NumericRemovalValue,anchor:Option<NumericRemovalAnchor>){
 use whole_prep::{NumericRemovalInversePreparation as Prep,NumericRemovalInverseStep as Step};let mut used=0;let mut complete=0;
 for cut in 0..500{let mut owner=None;let mut output=None;let mut frames=Vec::new();let mut budget=1;let birth=Prep::<XlsxMutation>::receive_demand();
  Prep::receive(sources,&mut owner,&mut issued(&mut used,birth,0,7)).unwrap();assert!(owner.is_none());Prep::receive(sources,&mut owner,&mut issued(&mut used,birth,1,7)).unwrap();let mut turn=0;
  loop{let state=owner.as_mut().unwrap();let(q,w)=state.demand(sources,budget).unwrap();assert_eq!(state.advance(proof,binding,sources,&mut frames,budget,&mut output,&mut issued(&mut used,q,w-1,7),|address,value|XlsxMutation::InsertCell(insert_cell::InsertCell{address,value,node:None})).work,0);
   if turn==cut{break}
   let result=state.advance(proof,binding,sources,&mut frames,budget,&mut output,&mut issued(&mut used,q,w,7),|address,value|XlsxMutation::InsertCell(insert_cell::InsertCell{address,value,node:None}));assert!(result.work<=w as u128);
   match result.result.unwrap(){Step::Progress(mark)=>assert!(mark.copied_bytes<=q.copy_bytes),Step::NeedFrames(mark,n)=>{assert!(mark.copied_bytes<=q.copy_bytes);frames.resize(n,Default::default())},Step::NeedWork(mark,n)=>{assert!(mark.copied_bytes<=q.copy_bytes);budget=n},Step::Ready(mark)=>{assert!(mark.copied_bytes<=q.copy_bytes);let v=output.take().unwrap();let [XlsxMutation::InsertCell(item)]=v.as_slice() else{panic!()};assert_eq!(item.address.worksheet.revision,format!("{:016x}",digest));assert!(match (typed,&item.value){(NumericRemovalValue::Number(bits),XlsxCellValue::Number(v))=>v.to_bits()==bits,(NumericRemovalValue::Boolean(a),XlsxCellValue::Boolean(b))=>a==*b,_=>false});complete+=1;break}}
   turn+=1;
  }
  let state=owner.as_mut().unwrap();state.begin_close(&mut issued(&mut used,birth,0,7)).unwrap();state.begin_close(&mut issued(&mut used,birth,1,7)).unwrap();assert!(state.demand(sources,budget).is_err());for _ in 0..30{let q=state.close_demand();assert!(matches!(state.close(&mut issued(&mut used,q,0,7)).result.unwrap(),RetainedCloneStep::Progress(_)));let done=state.close(&mut issued(&mut used,q,1,7)).result.unwrap();if matches!(done,RetainedCloneStep::Complete(_)){break}}
  assert!(state.terminal_is_empty());Prep::retire(&mut owner,&mut issued(&mut used,birth,1,7)).unwrap();assert!(owner.is_none());if complete>0{assert!(turn>30);break}
 }assert_eq!(complete,1);
}
"""
assert marker in s;s=s.replace(marker,'mod whole_prep {'+source+'}\n'+extra+marker,1)
needle=' let mut used=0;let birth=NumericRemovalRevision::receive_demand();let mut completed=0;'
assert needle in s;s=s.replace(needle,' whole(&proof,&binding,sources(),digest,typed,anchor);'+needle,1)
with tempfile.TemporaryDirectory(prefix='numeric-removal-inverse-preparation-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=60)
print('Numeric removal inverse orchestration passes revision, typed draft and close interruption cuts')
