use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering};

struct FailingAllocator;
static BEFORE_FAIL: AtomicIsize = AtomicIsize::new(-1);
#[global_allocator]
static TEST_ALLOCATOR: FailingAllocator = FailingAllocator;
unsafe impl GlobalAlloc for FailingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match BEFORE_FAIL.load(Ordering::Relaxed) {
            0 => return std::ptr::null_mut(),
            remaining if remaining > 0 => { BEFORE_FAIL.fetch_sub(1,Ordering::Relaxed); }
            _ => {}
        }
        unsafe {System.alloc(layout)}
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe {System.dealloc(ptr,layout)} }
}

use std::cell::Cell;

fn main() {
    let width=267;
    let height=131;
    let mut dense=Picture{width,pixels:vec![[1.0;3];width*height]};
    let mut sparse=SparseColors::new(width*height).unwrap();
    let mut copy=SparseColors::new(width*height).unwrap();
    let state=copy.retained_bytes();
    let index_page=TILES_PER_INDEX*size_of::<Option<ColorTile>>();
    let rgb_page=COLORS_PER_TILE*size_of::<PageColor>();
    let cell=Mask{left:width-1,top:height-1,width:1,height:1,values:vec![0.5]};
    let sampled=Cell::new(0);
    let sample=|_,_|{ sampled.set(sampled.get()+1); Some([0.25,0.5,0.0,1.0]) };
    let mut work=PaidSparseBlend::default();
    let locked=work.advance(&mut copy,width,&cell,&[],false,BlendBudget{work:24,capacity:index_page-1},sample,||false).unwrap();
    assert_eq!(locked,BlendReceipt{visited:1,work:1,..Default::default()});
    assert_eq!(copy.retained_bytes(),state);
    assert_eq!(sampled.get(),1);
    let not_funded=work.advance(&mut copy,width,&cell,&[],false,BlendBudget{work:24,capacity:index_page-1},sample,||false).unwrap();
    assert_eq!(not_funded,BlendReceipt::default());
    let allocated=work.advance(&mut copy,width,&cell,&[],false,BlendBudget{work:1,capacity:index_page},sample,||false).unwrap();
    assert_eq!(allocated,BlendReceipt{work:1,allocated:index_page,..Default::default()});
    assert_eq!(copy.retained_bytes(),state+index_page);
    let tail=((width*height) % COLORS_PER_TILE)*size_of::<PageColor>();
    assert!(tail<rgb_page);
    assert_eq!(work.advance(&mut copy,width,&cell,&[],false,BlendBudget{work:5,capacity:tail-1},sample,||false).unwrap(),BlendReceipt::default());
    let complete=work.advance(&mut copy,width,&cell,&[],false,BlendBudget{work:2,capacity:tail},sample,||false).unwrap();
    assert_eq!(complete,BlendReceipt{composited:1,work:2,allocated:tail,complete:true,..Default::default()});
    assert_eq!(copy.retained_bytes(),state+index_page+tail);
    assert_eq!(sampled.get(),1);
    assert_eq!(copy.color(width*height-1),Some(EXPECTED));
    assert_eq!(copy.color(width*height-2),Some(WHITE));
    allocation_refusal(width, height, index_page, tail, &cell);

    for pass in 0..28 {
        let mask=Mask{left:pass*2,top:pass,width:171,height:67,
            values:(0..171*67).map(|i|((i*3+pass)%17) as f64/16.0).collect()};
        let clip=Mask{left:pass,top:pass*2,width:199,height:75,
            values:(0..199*75).map(|i|((i*7+pass)%11) as f64/10.0).collect()};
        let paint=|x:usize,y:usize|Some([(x%13) as f64/13.0,(y%59) as f64/59.0,(x%21) as f64/20.0,(y%17) as f64/16.0]);
        BlendSpan::new().advance(&mut dense,&mask,std::slice::from_ref(&clip),pass%2==0,usize::MAX,paint);
        let mut span=PaidSparseBlend::default();
        let mut visited=0;
        for turn in 0..=mask.len()*3 {
            let maximum=BlendBudget{work:1+turn%21, capacity:if turn%5==0{0}else{index_page+rgb_page}};
            let before=sparse.retained_bytes();
            let report=span.advance(&mut sparse,width,&mask,std::slice::from_ref(&clip),pass%2==0,maximum,paint,||false).unwrap();
            assert!(report.work>=report.visited+report.composited);
            assert_eq!(report.allocated,sparse.retained_bytes()-before);
            visited+=report.visited;
            if report.complete {break;}
        }
        assert_eq!(visited,mask.len());
        assert!(span.pending.is_none());
    }
    for (index,color) in dense.pixels.into_iter().enumerate() {
        assert_eq!(sparse.color(index).unwrap().map(f64::to_bits),color.map(f64::to_bits));
    }
}

fn allocation_refusal(width:usize, height:usize, index_page:usize, tail:usize, cell:&Mask) {
    let mut colors=SparseColors::new(width*height).unwrap();
    let mut cursor=PaidSparseBlend::default();
    let samples=Cell::new(0);
    let sample=|_,_|{ samples.set(samples.get()+1); Some([0.25,0.5,0.0,1.0]) };
    let before=colors.retained_bytes();
    BEFORE_FAIL.store(1,Ordering::Relaxed);
    let failed = cursor.advance(&mut colors,width,cell,&[],false,BlendBudget{work:24,capacity:index_page+tail},sample,||false);
    BEFORE_FAIL.store(-1,Ordering::Relaxed);
    let failed=failed.unwrap_err();
    assert_eq!(failed.error,CanvasError::Capacity);
    assert_eq!(failed.receipt,BlendReceipt{visited:1,work:3,allocated:index_page,..Default::default()});
    assert_eq!(colors.retained_bytes(),before+index_page);
    let snapshot=colors.color(width*height-1);
    let cancel=cursor.advance(&mut colors,width,cell,&[],false,BlendBudget{work:10,capacity:tail},sample,||true).unwrap_err();
    assert_eq!(cancel.error,CanvasError::Cancelled);
    assert_eq!(cancel.receipt,BlendReceipt::default());
    assert_eq!(colors.color(width*height-1),snapshot);
    assert_eq!(colors.retained_bytes(),before+index_page);
    let resumed=cursor.advance(&mut colors,width,cell,&[],false,BlendBudget{work:10,capacity:tail},sample,||false).unwrap();
    assert_eq!(resumed,BlendReceipt{composited:1,work:2,allocated:tail,complete:true,..Default::default()});
    assert_eq!(samples.get(),1);
    assert_eq!(colors.color(width*height-1),Some(EXPECTED));
}
