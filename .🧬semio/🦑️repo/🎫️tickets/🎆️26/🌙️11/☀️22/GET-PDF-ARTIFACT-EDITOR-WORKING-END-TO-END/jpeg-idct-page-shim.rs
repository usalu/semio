extern crate self as semio_framework_value_control_contract;
const FANOUT:usize=16;const PAGE_BYTES:usize=4096;
#[derive(Debug)]enum PagedListRefusalKind{OwnershipLimit,InvariantViolated}
#[derive(Debug)]struct PagedListError{kind:PagedListRefusalKind,reason:&'static str}
struct RetainedWorkOutcome<T,E>{result:Result<T,E>,work:u128}
// @EXTRACT_PAGES@
fn witness_list<T:Copy>(items:&[T])->PagedList<T,{usize::MAX}>{
 let n=(4096/std::mem::size_of::<T>()).max(1);let pages:Vec<&[T]>=items.chunks(n).collect();assert!(!pages.is_empty());let mut height=0;let mut max=pages.len()-1;while max!=0{max>>=4;height+=1}
 fn build<T:Copy>(pages:&[&[T]],height:usize,start:usize)->Page<T>{if height==0{return Page::Leaf{items:pages[start].to_vec(),slots:pages[start].len()}}let mut children:[Vec<Page<T>>;16]=std::array::from_fn(|_|Vec::new());let span=16usize.pow((height-1)as u32);for(i,child)in children.iter_mut().enumerate(){let next=start+i*span;if next<pages.len(){child.push(build(pages,height-1,next));}}Page::Branch{height,children}}
 PagedList{root:vec![build(&pages,height,0)],length:items.len(),capacity:items.len(),allocated:0,payload_page_bytes:4096,reservation_epoch:0}
}
