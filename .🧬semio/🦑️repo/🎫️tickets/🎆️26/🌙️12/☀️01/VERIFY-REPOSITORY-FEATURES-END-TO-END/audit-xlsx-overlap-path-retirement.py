"""🧪 Exercise the actual staged close driver with native list operations."""
from pathlib import Path
p=Path(__file__).resolve().parent
s=(p/'audit-xlsx-overlap-paged-cleanup.py').read_text()
anchor="s=s.replace(anchor,extra+"
assert s.count(anchor)==1
addition = r'''
driver=(p/'xlsx-overlap-path-retirement-stage.rs').read_text()
driver=driver[driver.index('#[must_use]'):].replace("RetainedAllocationEffect<'_>",'RetainedAllocationEffect')
s=s.replace("addon=r\"\"\"", "driver="+repr(driver)+"\naddon=r\"\"\"")
s=s.replace("\"\"\".replace('METHODS',methods)+'\\n'+release_body", "\"\"\".replace('METHODS',methods)+'\\n'+release_body+'\\nuse std::mem::ManuallyDrop;\\n'+driver+"+repr("""
pub fn driver_law(){
 let mut path=PathOwner::new();for node in 0..4{path.push(PathEntry{node,right:node%2==0});}
 let empty=PagedList{root:Vec::new(),length:0,capacity:0,allocated:0,payload_page_bytes:size_of::<PathEntry>()};
 let pages=std::mem::replace(&mut path.list,empty);let mut owner=RetiringPath::begin(pages);let mut output=None;let mut pops=0;let mut releases=0;
 loop {
  let length=owner.pages.length;let allocated=owner.pages.allocated;let before=FREES.load(std::sync::atomic::Ordering::SeqCst);
  let mut no=RetainedAllocationEffect{remaining:0,done:0,grant:PathOwner::grant(),attempted:None};
  match owner.step(&mut output,&mut no){RetireTurn::Complete=>break,RetireTurn::Item(turn)=>assert_eq!(turn.work,0),RetireTurn::Page(turn)=>assert_eq!(turn.work,0)}
  assert_eq!(owner.pages.length,length);assert_eq!(owner.pages.allocated,allocated);assert_eq!(before,FREES.load(std::sync::atomic::Ordering::SeqCst));
  let q=if length>0{owner.pages.pop_source_work_demand().unwrap()}else{1};let mut effect=RetainedAllocationEffect{remaining:q,done:0,grant:PathOwner::grant(),attempted:None};
  match owner.step(&mut output,&mut effect){RetireTurn::Complete=>panic!("premature completion"),RetireTurn::Item(turn)=>{assert_eq!(turn.work,q as u128);assert!(output.take().is_some());pops+=1;assert_eq!(before,FREES.load(std::sync::atomic::Ordering::SeqCst));},RetireTurn::Page(turn)=>{assert_eq!(turn.work,1);let Ok(PagedListReleaseOutcome::Ready(done))=turn.result else{panic!("release failed")};assert_eq!(allocated-owner.pages.allocated,done.released_allocation_bytes);assert_eq!(FREES.load(std::sync::atomic::Ordering::SeqCst)-before,usize::from(done.released_allocation_bytes>0));releases+=1;}}
 }
 assert_eq!(pops,4);assert!(releases>1);println!("resident driver proof: {} pops, {} releases",pops,releases);let before=FREES.load(std::sync::atomic::Ordering::SeqCst);assert!(owner.finish().is_ok());assert_eq!(before,FREES.load(std::sync::atomic::Ordering::SeqCst));
}
"""))
s=s.replace("harness=root+", "law=law.rsplit('\\n}',1)[0]+'\\n staged::driver_law();\\n}'\nharness=root+")
'''
s=s.replace(anchor,'extra += '+repr(addition)+'\n'+anchor,1)
exec(compile(s,str(p/'audit-xlsx-overlap-path-retirement.py'),'exec'),{'__file__':str(p/'audit-xlsx-overlap-path-retirement.py'),'__name__':'__main__'})
