use std::{mem::size_of, sync::Arc};
use semio_framework_value_persistent::{work::RetainedWorkLedger, RetainedCloneGrant};

#[derive(Default, Debug)]
pub struct PagedRaster {
    pub width: u32,
    pub height: u32,
    pub samples: semio_framework_value_persistent::list::PagedList<[u8; 4], {usize::MAX}>,
}

struct Asset { id: String, image: Arc<PagedRaster> }
fn attempt(work: &mut RetainedWorkLedger, assets: &mut Vec<Asset>, id: &mut String, image: &Arc<PagedRaster>) -> bool {
    if !work.vec_slot(assets).unwrap() || !work.copy_bytes(size_of::<Arc<PagedRaster>>()) { return false; }
    let image = Arc::clone(image);
    work.vec_push(assets, Asset { id: std::mem::take(id), image }).unwrap_or_else(|_| panic!("placement"));
    true
}
fn grant(copy: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 2 }
}
fn main() {
    let mut raster=PagedRaster{width:1,height:1,..Default::default()}; while !raster.samples.has_reserved_slot(){let bytes=raster.samples.next_allocation_bytes().unwrap(); raster.samples.reserve_one_cold(bytes).unwrap();} raster.samples.push_reserved([1,2,3,4]).unwrap(); let image=Arc::new(raster); let pointer=image.samples.get(0).unwrap() as *const [u8;4];
    let mut assets=Vec::with_capacity(1); let mut id=String::from("a");
    let mut denied=RetainedWorkLedger::new(grant(size_of::<Asset>()));
    assert!(!attempt(&mut denied,&mut assets,&mut id,&image)); assert!(assets.is_empty()); assert_eq!(Arc::strong_count(&image),1);
    let mut allowed=RetainedWorkLedger::new(grant(size_of::<Asset>()+size_of::<Arc<PagedRaster>>()));
    assert!(attempt(&mut allowed,&mut assets,&mut id,&image)); assert_eq!(allowed.receipt().copied_bytes,size_of::<Asset>()+size_of::<Arc<PagedRaster>>());
    assert!(Arc::ptr_eq(&assets[0].image,&image)); assert_eq!(assets[0].image.samples.get(0).unwrap() as *const [u8;4],pointer); assert_eq!(assets[0].id,"a");
    drop(assets);assert_eq!(Arc::strong_count(&image),1);
    println!("funded arc copy and refusal passed");
}
