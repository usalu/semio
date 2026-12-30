use std::{alloc::{GlobalAlloc, Layout, System}, cell::RefCell, marker::PhantomData, sync::atomic::{AtomicUsize, Ordering::Relaxed}};
type Fault = &'static str;
fn fault(message: &'static str) -> Fault { message }
enum PdfFault { SvgExportLimit }
fn refuse(_: PdfFault, _: &'static str) -> Fault { "svg-export-limit" }
static WATCH: AtomicUsize = AtomicUsize::new(0);
static REFUSE: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
struct Observer;
unsafe impl GlobalAlloc for Observer {
    unsafe fn alloc(&self, layout: Layout)->*mut u8 {
        let watch=WATCH.load(Relaxed);
        if watch>0 && layout.size()>=watch { COUNT.fetch_add(1,Relaxed); }
        let refuse=REFUSE.load(Relaxed);
        if refuse>0 && layout.size()>=refuse { return std::ptr::null_mut(); }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p:*mut u8, layout:Layout) { unsafe {System.dealloc(p,layout)} }
}
#[global_allocator] static OBSERVER:Observer=Observer;
struct PageObject { text: String, quad: [(f64, f64); 4] }
struct PdfPage { objects: RefCell<Vec<PageObject>> }
struct PdfSnapshot { pages: Vec<PdfPage> }
struct Layers;
impl Layers { fn new(_: &PdfSnapshot, _: &str) -> Self { Self } }
struct FontMeasurements<'a>(PhantomData<&'a PdfSnapshot>);
impl<'a> FontMeasurements<'a> { fn new(_: &'a PdfSnapshot) -> Self {Self(PhantomData)} }
#[derive(Copy, Clone)] struct PageViewport;
impl PageViewport{fn point(self,x:f64,y:f64)->(f64,f64){(x,y)}}
fn visit_page_texts<E>(snapshot: &PdfSnapshot, index: usize, page:&PdfPage, metrics: &mut FontMeasurements<'_>, layers:Option<&Layers>, mut visit:impl FnMut(PageObject)->Result<(),E>)->Result<(),E> {
    for object in page_texts(snapshot,index,page,metrics,layers) { visit(object)?; }
    Ok(())
}
fn page_texts(_: &PdfSnapshot, _: usize, page:&PdfPage, _: &mut FontMeasurements<'_>, _:Option<&Layers>)->Vec<PageObject> {
    std::mem::take(&mut *page.objects.borrow_mut())
}
fn snapshot(text:String)->PdfSnapshot {
    PdfSnapshot{pages:vec![PdfPage{objects:RefCell::new(vec![PageObject{text,quad:[(2.0,3.0),(14.0,3.0),(14.0,9.0),(2.0,9.0)]}])}]}
}
fn make_small()->PdfSnapshot { snapshot(String::from(SMALL)) }
BASE
NEW
ESCAPED
fn main(){
    let old = baseline(&make_small(),0,PageViewport);
    let size = old.len();
    let accepted = text_overlay(&make_small(),0,PageViewport,size).unwrap();
    assert_eq!(accepted,old);
    assert_eq!(text_overlay(&make_small(),0,PageViewport,size-1).unwrap_err(),"svg-export-limit");
    let giant=snapshot("w".repeat(512*1024));
    COUNT.store(0,Relaxed); WATCH.store(256*1024,Relaxed);
    let oversized=baseline(&giant,0,PageViewport);
    WATCH.store(0,Relaxed);
    assert!(oversized.len() > 512*1024);
    assert!(COUNT.load(Relaxed)>0);
    let giant=snapshot("w".repeat(512*1024));
    COUNT.store(0,Relaxed); WATCH.store(256*1024,Relaxed);
    let refused=text_overlay(&giant,0,PageViewport,512);
    WATCH.store(0,Relaxed);
    assert_eq!(refused.unwrap_err(),"svg-export-limit");
    assert_eq!(COUNT.load(Relaxed),0);
    let denied=make_small();
    REFUSE.store(64,Relaxed);
    let partial=text_overlay(&denied,0,PageViewport,size);
    REFUSE.store(0,Relaxed);
    assert_eq!(partial.unwrap_err(),"there is not enough memory to collect the SVG text");
    print!("<svg>{accepted}</svg>");
}
