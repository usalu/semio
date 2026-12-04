"""🧪 Join a real preview guard and a populated paged overlap path."""
from pathlib import Path
import runpy
p=Path(__file__).resolve().parent
v=runpy.run_path(str(p/'audit-xlsx-preview-close-guard.py'))
head=v['head'][v['head'].index('use std::sync::Arc;'):]
head=head.replace('AtomicUsize,Ordering','AtomicUsize,Ordering as AtomicOrdering').replace('Ordering::SeqCst','AtomicOrdering::SeqCst')
head=head.replace('struct Vacancy{closing:bool,complete:bool}', 'struct Vacancy{closing:bool,complete:bool,sweep:ArrayOverlapSweep}')
preview=head+v['advance']+v['begin']+v['diff']+'\n}\n'
s=(p/'audit-xlsx-overlap-path-retirement.py').read_text()
start=s.index('pub fn driver_law(){')
end=s.index('\n"""))',start)
joined=r"""
pub fn driver_law(){
 let mut sweep=ArrayOverlapSweep::default();
 for col in 0..64 {while let Some(d)=sweep.next_storage(){sweep.reserve(d).unwrap();}assert!(sweep.record([1,col*2,1,col*2]).unwrap());}
 for _ in 0..100_000 {if sweep.active_insert.as_ref().is_some_and(|c|c.depth>=2){break;}let (_,status)=sweep.advance(1);assert_ne!(status,OverlapStatus::Clear);}
 let depth=sweep.active_insert.as_ref().expect("active path").depth;assert!(depth>=2);
 let mut preview=ArrayCreationPreview{snapshot:Arc::new(XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(())}}]}),creation:Some(Creation{formula:"A1".into(),worksheet:Address{node_path:vec![0]}}),part_index:0,vacancy:Vacancy{closing:false,complete:true,sweep},content:Some(FormulaContentCursor),refused:false};
 preview.begin_retirement();let mut output=None;let mut pops=0;let mut releases=0;
 loop {
  assert!(preview.advance(1).is_err());assert!(preview.prepared_diff().is_err());assert_eq!(SWEEP.load(AtomicOrdering::SeqCst),0);assert_eq!(DIFF.load(AtomicOrdering::SeqCst),0);
  let path=&mut preview.vacancy.sweep.active_insert.as_mut().unwrap().path.list;
  let length=path.length;let allocated=path.allocated;let before=FREES.load(std::sync::atomic::Ordering::SeqCst);
  let mut no=RetainedAllocationEffect{remaining:0,done:0,grant:PathOwner::grant(),attempted:None};
  match retire_path_step(path,&mut output,&mut no){RetireTurn::Complete=>break,RetireTurn::Item(turn)=>assert_eq!(turn.work,0),RetireTurn::Page(turn)=>assert_eq!(turn.work,0)}
  assert_eq!(path.length,length);assert_eq!(path.allocated,allocated);assert_eq!(before,FREES.load(std::sync::atomic::Ordering::SeqCst));
  let q=if length>0{path.pop_source_work_demand().unwrap()}else{1};let mut effect=RetainedAllocationEffect{remaining:q,done:0,grant:PathOwner::grant(),attempted:None};
  match retire_path_step(path,&mut output,&mut effect){RetireTurn::Complete=>panic!("premature completion"),RetireTurn::Item(turn)=>{assert_eq!(turn.work,q as u128);assert!(output.take().is_some());pops+=1;},RetireTurn::Page(turn)=>{assert_eq!(turn.work,1);let Ok(PagedListReleaseOutcome::Ready(done))=turn.result else{panic!("release failed")};assert_eq!(allocated-path.allocated,done.released_allocation_bytes);assert_eq!(FREES.load(AtomicOrdering::SeqCst)-before,usize::from(done.released_allocation_bytes>0));releases+=1;}}
 }
 assert_eq!(pops,depth);assert!(releases>1);
 let before=FREES.load(AtomicOrdering::SeqCst);preview.vacancy.sweep.active_insert=None;assert_eq!(before,FREES.load(AtomicOrdering::SeqCst));
 while preview.vacancy.sweep.next_release_bytes()!=0 {let n=preview.vacancy.sweep.next_release_bytes();assert_eq!(preview.vacancy.sweep.release_storage(n),n);}
 let sweep=&preview.vacancy.sweep;assert!(sweep.pending.is_none()&&sweep.active.is_none()&&sweep.expired.is_none()&&sweep.sift.is_none());
 assert!(sweep.active_insert.is_none()&&sweep.ready_expiry.is_none()&&sweep.next_release_bytes()==0);
 assert!(preview.advance(1).is_err());assert!(preview.prepared_diff().is_err());
 println!("joined preview/active path: {pops} pops, {releases} releases, baseline overlap");
}
"""
s=s[:start]+preview+joined+s[end:]
exec(compile(s,str(p/'audit-xlsx-overlap-preview-joined.py'),'exec'),{'__file__':str(p/'audit-xlsx-overlap-preview-joined.py'),'__name__':'__main__'})
