"""🧪 Fund real PagedList page growth inside the staged overlap scanner."""
from pathlib import Path
p=Path(__file__).resolve().parent
s=(p/'audit-xlsx-overlap-paged-integrated.py').read_text()
s=s.replace("prior=runpy.run_path(str(p/'audit-xlsx-overlap-active-insert.py'))","import ast\nprior_file=p/'audit-xlsx-overlap-active-insert.py'\nprior_text=prior_file.read_text()\nprior={'__file__':str(prior_file)}\nexec(compile(prior_text[:prior_text.index('gen=ticket/')],str(prior_file),'exec'),prior)\nprior['layout']=next(ast.literal_eval(n.value) for n in ast.walk(ast.parse(prior_text)) if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=='layout' for t in n.targets))")
def replace(old,new):
 global s
 assert s.count(old)==1,(old[:90],s.count(old));s=s.replace(old,new,1)
replace("    piece('    pub fn pop(&mut self)', '    /// ♻️ Returns the exact physical byte grant')]).replace", "    piece('    pub fn pop(&mut self)', '    /// ♻️ Returns the exact physical byte grant'),\n    piece('    pub fn next_allocation_bytes(&self)', '    /// 📃️ Reserves one original metadata'),\n    piece('    #[track_caller] fn reserve_page_using_for_limit<', '    /// ⏩️ Quotes the original reserved node')]).replace")
replace("#[derive(Debug)] enum PagedListRefusalKind {OwnershipLimit,InvariantViolated}", "#[derive(Debug,Clone,Copy)] enum PagedListRefusalKind {OwnershipLimit,AllocationFailed,InvariantViolated}")
replace("struct PagedList<T,const N:usize>{root:Vec<Page<T>>,length:usize,capacity:usize,payload_page_bytes:usize}", r"""
#[derive(Default)] struct PagedListProgress{work:u64,progressed:bool,allocated_bytes:usize,placed_bytes:usize}
struct PagedListAllocationError{work:u64,allocated_bytes:usize,kind:PagedListRefusalKind,reason:&'static str}
enum PagedListReservationFailure{Work(ValueError),Allocation{error:PagedListAllocationError,copied_bytes:usize}}
impl From<PagedListAllocationError> for PagedListReservationFailure{fn from(error:PagedListAllocationError)->Self{Self::Allocation{error,copied_bytes:0}}}
unsafe trait PageAllocation{fn reserve<T>(owner:&mut Vec<T>,slots:usize,actual:Option<&mut Option<usize>>)->Result<(),std::collections::TryReserveError>;}
struct Real;unsafe impl PageAllocation for Real{fn reserve<T>(owner:&mut Vec<T>,slots:usize,actual:Option<&mut Option<usize>>)->Result<(),std::collections::TryReserveError>{let result=owner.try_reserve_exact(slots);if let Some(a)=actual{*a=Some(if result.is_ok(){owner.capacity()*size_of::<T>()}else{0});}result}}
struct Fail;unsafe impl PageAllocation for Fail{fn reserve<T>(_:&mut Vec<T>,_:usize,actual:Option<&mut Option<usize>>)->Result<(),std::collections::TryReserveError>{if let Some(a)=actual{*a=Some(0)}let mut v=Vec::<u8>::new();v.try_reserve(usize::MAX)}}
struct PagedList<T,const N:usize>{root:Vec<Page<T>>,length:usize,capacity:usize,allocated:usize,payload_page_bytes:usize}
""")
replace("pub struct RetainedAllocationEffect {pub remaining:u64,pub done:u64,pub grant:RetainedCloneGrant}","pub struct RetainedAllocationEffect {pub remaining:u64,pub done:u64,pub grant:RetainedCloneGrant,pub attempted:Option<usize>}")
replace("pub fn remaining_work_units(&self)","pub fn maximum_work_units(&self)->u64{self.remaining} pub fn actual(&mut self)->&mut Option<usize>{&mut self.attempted} pub fn remaining_work_units(&self)")
replace("Self{list:PagedList{root:vec![Page::Leaf{items:Vec::with_capacity(AVL_DEPTH),slots:AVL_DEPTH}],length:0,capacity:AVL_DEPTH,payload_page_bytes:AVL_DEPTH*size_of::<PathEntry>()}}", "Self{list:PagedList{root:Vec::new(),length:0,capacity:0,allocated:0,payload_page_bytes:size_of::<PathEntry>()}}")
replace("  let q=self.list.push_reserved_source_work_demand().unwrap();let mut input=Some(value);",r"""
  while !self.list.has_reserved_slot(){
   let bytes=self.list.next_allocation_bytes().unwrap();let copy=self.list.next_reserve_copy_byte_demand().unwrap();let depth=self.list.next_reserve_depth_demand().unwrap();
   let before=(self.list.length,self.list.capacity,self.list.allocated);let grant=Self::grant();
   let mut no=RetainedAllocationEffect{remaining:0,done:0,grant,attempted:None};
   let denied=self.list.reserve_page_using_for_limit::<Real>(bytes,4096,Some(&mut no)).unwrap();assert!(!denied.progressed);assert_eq!(before,(self.list.length,self.list.capacity,self.list.allocated));assert_eq!(no.attempted,None);
   let mut failure=RetainedAllocationEffect{remaining:100,done:0,grant,attempted:None};
   let failed=self.list.reserve_page_using_for_limit::<Fail>(bytes,4096,Some(&mut failure));assert!(failed.is_err());assert_eq!(failure.done,1);assert_eq!(failure.attempted,Some(0));assert_eq!(before,(self.list.length,self.list.capacity,self.list.allocated));
   let mut effect=RetainedAllocationEffect{remaining:100,done:0,grant,attempted:None};
   assert!(grant.maximum_copy_bytes>=copy&&grant.maximum_depth>=depth);
   let actual=self.list.reserve_page_using_for_limit::<Real>(bytes,4096,Some(&mut effect)).unwrap();assert!(actual.progressed);assert_eq!(effect.done,1);assert_eq!(effect.attempted,Some(actual.allocated_bytes));
  }
  let q=self.list.push_reserved_source_work_demand().unwrap();let mut input=Some(value);
""")
s=s.replace('static ALIVE:std::sync::atomic::AtomicUsize','pub fn max_pages()->usize{MAX_PAGES.load(std::sync::atomic::Ordering::SeqCst)}\nstatic MAX_PAGES:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);\nstatic ALIVE:std::sync::atomic::AtomicUsize')
s=s.replace('assert_eq!(effect.attempted,Some(actual.allocated_bytes));','assert_eq!(effect.attempted,Some(actual.allocated_bytes));MAX_PAGES.fetch_max(self.list.capacity,std::sync::atomic::Ordering::SeqCst);')
s=s.replace("harness=root+'\\nmod old","law=law.rsplit('\\n}',1)[0]+'\\n assert!(staged::max_pages()>1);\\n}'\nharness=root+'\\nmod old")
replace('remaining:1,done:0,grant:Self::grant()', 'remaining:1,done:0,grant:Self::grant(),attempted:None')
replace('remaining:q,done:0,grant:Self::grant()', 'remaining:q,done:0,grant:Self::grant(),attempted:None')
s=s.replace('#[derive(Default)] struct PagedListProgress','#[derive(Debug,Default)] struct PagedListProgress').replace('struct PagedListAllocationError{','#[derive(Debug)] struct PagedListAllocationError{').replace('enum PagedListReservationFailure{','#[derive(Debug)] enum PagedListReservationFailure{')
s=s.replace("print('actual path bodies wired to overlap AVL; randomized live scanner parity and early cleanup passed')", "print('real page reservation and injected allocator failure wired to overlap scanner passed')")
exec(compile(s,str(p/'audit-xlsx-overlap-paged-growth.py'),'exec'),{'__file__':str(p/'audit-xlsx-overlap-paged-growth.py'),'__name__':'__main__'})
