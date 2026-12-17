use semio_framework_pixels::{RasterImage, editing::PixelFloodSelectionJob};
use std::sync::Arc;

fn run(sparse: bool) {
    let mut pixels = vec![0u8; 512*512*4];
    for px in pixels.chunks_exact_mut(4) { px[3] = 255; }
    if sparse { for y in 120..137 { for x in 90..113 { pixels[(y*512+x)*4] = 255; } } }
    let seed = if sparse { [90,120] } else { [0,0] };
    let image = Arc::new(RasterImage { width:512, height:512, pixels });
    let mut owned = PixelFloodSelectionJob::new(image.clone(),seed[0],seed[1],0).unwrap();
    let mut borrowed = PixelFloodSelectionJob::new_scoped(512,512,&image.pixels,seed[0],seed[1],0).unwrap();
    owned.reserve_queue().unwrap(); borrowed.reserve_queue().unwrap();
    let (mut steps,mut work,mut written)=(0usize,0usize,0usize);
    loop {
        let a=owned.advance(254).unwrap(); let b=borrowed.advance_scoped(254,None,&image.pixels).unwrap();
        assert_eq!(a.done,b.done); assert_eq!(owned.last_work_units(),borrowed.last_work_units());
        assert_eq!(owned.last_write_bytes(),borrowed.last_write_bytes());
        steps+=1;work+=owned.last_work_units();written+=owned.last_write_bytes();
        if a.done { break; }
        assert!(steps<100_000);
    }
    assert_eq!(owned.result().unwrap(),borrowed.result().unwrap());
    assert_eq!(owned.result_bounds().unwrap(),borrowed.result_bounds().unwrap());
    let selected=owned.result().unwrap().iter().filter(|v|**v!=0).count();
    assert_eq!(selected,if sparse{23*17}else{512*512});
    println!("{} steps={} work={} writes={} selected={} scratch_owned={} scratch_scoped={}",if sparse{"sparse"}else{"full"},steps,work,written,selected,owned.storage_capacity_bytes(),borrowed.storage_capacity_bytes());
    std::mem::forget(owned); std::mem::forget(borrowed); std::mem::forget(image);
}
fn main(){run(true);run(false);}
