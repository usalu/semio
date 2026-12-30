extern crate self as semio_framework_value_control_contract;
const FANOUT:usize=16;const PAGE_BYTES:usize=4096;
#[derive(Debug)]enum PagedListRefusalKind{OwnershipLimit,InvariantViolated}
#[derive(Debug)]struct PagedListError{kind:PagedListRefusalKind,reason:&'static str}
struct RetainedWorkOutcome<T,E>{result:Result<T,E>,work:u128}
// @EXTRACT_PAGES@
fn witness_plane(block:[i32;64])->PagedList<[i32;64],{usize::MAX}>{
 let mut low:[Vec<Page<[i32;64]>>;16]=std::array::from_fn(|_|Vec::new());low[0].push(Page::Leaf{items:vec![block;16],slots:16});
 let mut high:[Vec<Page<[i32;64]>>;16]=std::array::from_fn(|_|Vec::new());high[1].push(Page::Branch{height:1,children:low});
 PagedList{root:vec![Page::Branch{height:2,children:high}],length:17*16,capacity:17*16,allocated:0,payload_page_bytes:4096,reservation_epoch:0}
}
