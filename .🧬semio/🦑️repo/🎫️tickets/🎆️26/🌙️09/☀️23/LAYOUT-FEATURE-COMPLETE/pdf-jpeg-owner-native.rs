// 🧪️ Mounts the live JPEG dispatcher and resource emission under a minimal PDF document.
use pdf_jpeg_source::PdfJpegOriginal;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure, StepContext};
use semio_framework_value::{ByteReadSource,RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind,paged::PagedBytes,retirement::controlled::ControlledRetirement};
use std::path::PathBuf;

const MAX_LAYOUT_EXPORT_ORIGINAL_ASSET_BYTES: usize = 64<<20;
const MAX_LAYOUT_EXPORT_IMAGE_PIXELS: u64 = 64<<20;
const MAX_LAYOUT_EXPORT_PIXELS: u64 = 4<<20;
const OUTPUT_BODY_BYTES: usize = 8192;
type OriginalDonor = ControlledRetirement<PagedBytes<MAX_LAYOUT_EXPORT_ORIGINAL_ASSET_BYTES>>;
const STOCK: RetainedCloneGrant = RetainedCloneGrant {maximum_copy_bytes: usize::MAX/4, maximum_capacity_bytes: usize::MAX/4,
    maximum_release_bytes: usize::MAX/4, maximum_items: usize::MAX/4, maximum_depth: 64};
const TURN: RetainedCloneGrant = RetainedCloneGrant {maximum_copy_bytes: 64*1024, maximum_capacity_bytes: 64*1024,
    maximum_release_bytes: 64*1024, maximum_items: 256, maximum_depth: 64};

#[derive(PartialEq)]
enum LayoutExportKind { Pdf }
enum PagedRasterFormat { Jpeg }
#[derive(PartialEq)]
enum PdfSection { ImageRgb, Other }
struct PdfRaster { reduced: bool, width: u32, height: u32, resource: Option<usize>, rgba: RasterStorage }
enum RasterStorage { PdfJpegStream }
enum PdfItem {
    Image {x:f64,y:f64,width:f64,height:f64,rotation:f64,affine:Option<[f64;6]>,card:Option<usize>,link:Option<usize>,placeholder:bool,raster:Option<PdfRaster>},
    Other,
}
struct Items(Vec<PdfItem>);
impl Items {
    fn get(&self, item:usize)->Option<&PdfItem> {self.0.get(item)}
    fn get_mut(&mut self, item:usize)->Option<&mut PdfItem> {self.0.get_mut(item)}
    fn entry_depth(&self, _:usize)->Result<usize,ValueError> {Ok(1)}
}
struct Link {width:u32,height:u32,color_profile:Option<String>}
struct Snapshot {links:Vec<Link>}
struct Request {kind:LayoutExportKind,snapshot:Snapshot}
struct Page {width:f64,height:f64}
struct Owners {pdf_jpeg:Option<PdfJpegOriginal>}
struct Fidelity {item:usize,owners:Owners}
struct LayoutExportJob {request:Option<Request>,fidelity:Option<Fidelity>,pdf_items:Items,pdf_pages:Vec<Page>,image_budget:reduce::ImageBudget,
    pdf_section:PdfSection,pdf_primitive_cursor:usize,pdf_item_cursor:usize,output:ChunkRope}
impl LayoutExportJob {
    fn page_ordinal_for_item(&self,item:usize)->Option<usize>{(item == 0).then_some(0)}
    fn requires_original_image(&self,_:&Link)->bool{true}
}
mod reduce {
    #[derive(Copy,Clone)]
    pub(super) struct ImageBudget(pub usize);
    impl ImageBudget {
        pub(super) fn sole_placement(self)->bool{self.0==1}
        pub(super) fn remove_streamed_pdf(&mut self,_:&super::PdfItem)->Result<(),&'static str>{assert_eq!(self.0,1);self.0=0;Ok(())}
    }
    pub(super) fn full_pdf_dimensions(item:&super::PdfItem)->Option<(u32,u32)>{
        let super::PdfItem::Image {width,height,..}=item else{return None};
        let pixels=|edge:&f64| (edge*(300.0/72.0)-1e-6).ceil() as u32;
        Some((pixels(width),pixels(height)))
    }
}
pub(crate) struct ChunkRope(Vec<u8>);
pub(crate) struct OutputWork(RetainedCloneGrant);
impl ChunkRope {
    fn has_room(&self, len:usize)->bool { self.0.len()+len < 64<<20 }
    fn append(&mut self, bytes:&[u8], work:&mut OutputWork)->Result<(),String> {
        work.copy(bytes.len(),1)?;
        self.0.extend_from_slice(bytes);
        Ok(())
    }
}
impl OutputWork {
    fn copy(&mut self, bytes:usize,depth:usize)->Result<(),String> {
        assert!(bytes<=self.0.maximum_copy_bytes&&depth<=self.0.maximum_depth);
        self.0.maximum_copy_bytes-=bytes;
        Ok(())
    }
}

fn job(multiple:bool, rotate:bool)->LayoutExportJob {
    let (width,height)=(595.2755905511812,841.8897637795276);
    LayoutExportJob {
        request:Some(Request{kind:LayoutExportKind::Pdf,snapshot:Snapshot{links:vec![Link{width:2481,height:3508,color_profile:None}]}}),
        fidelity:Some(Fidelity{item:0,owners:Owners{pdf_jpeg:None}}),pdf_pages:vec![Page{width,height}],
        pdf_items:Items(vec![PdfItem::Image{x:0.,y:0.,width,height,rotation:if rotate{0.25}else{0.},affine:None,card:None,link:Some(0),placeholder:false,raster:None}]),
        image_budget:reduce::ImageBudget(if multiple{2}else{1}),pdf_section:PdfSection::Other,pdf_primitive_cursor:0,pdf_item_cursor:0,output:ChunkRope(Vec::new()),
    }
}

pub(crate) fn verify() {
    let folder=PathBuf::from(std::env::args_os().nth(1).unwrap());
    for (index,(name, mode)) in [("baseline-420-ycbcr",0),("baseline-gray",0),("progressive",1),
        ("truncated-scan-valid-header",2),("baseline-420-ycbcr",3),("baseline-420-ycbcr",4),("baseline-420-ycbcr",5)].into_iter().enumerate() {
        let data=std::fs::read(folder.join(format!("{name}.jpg"))).unwrap();
        let mut donor=OriginalDonor::retain(PagedBytes::try_from_slice(&data).unwrap());
        let addr=donor.original().unwrap().contiguous_at(0).unwrap().as_ptr();
        let mut caller=OriginalJobFixtureCaller::admit(OperationId(9040+index as u64),Generation(1),STOCK,semio_framework_job::default_now_us,u64::MAX,u64::MAX);
        let mut job=job(mode == 4, mode == 5);
        let denied=RetainedCloneGrant{maximum_copy_bytes:0,..TURN};
        let initial=job.pdf_jpeg_delivery_demand(PagedRasterFormat::Jpeg).unwrap();
        if mode==4||mode==5 {
            assert!(initial.is_none());
            assert!(caller.turn(TURN, |cx|job.deliver_pdf_jpeg(PagedRasterFormat::Jpeg,&mut donor,cx)).unwrap().is_none());
        } else {
            assert!(initial.is_some());
            assert_eq!(caller.turn(denied, |cx|job.deliver_pdf_jpeg(PagedRasterFormat::Jpeg,&mut donor,cx)).unwrap(),Some(false));
            assert!(donor.original_is_untouched());
            let mut answer=None;
            for step in 0..200_000 {
                if mode==3&&step==10 {
                    caller.cancel().cancel_now();
                    assert_eq!(caller.turn(TURN,|cx|job.deliver_pdf_jpeg(PagedRasterFormat::Jpeg,&mut donor,cx)).unwrap(),Some(false));
                    assert!(donor.terminal_is_empty());
                    break;
                }
                let quote=job.pdf_jpeg_delivery_demand(PagedRasterFormat::Jpeg).unwrap();
                let result=caller.turn(TURN,|cx|job.deliver_pdf_jpeg(PagedRasterFormat::Jpeg,&mut donor,cx));
                if !matches!(result,Ok(Some(false))) {
                    assert!(quote.is_some()||mode==1,"{name} / {mode} returned {result:?} without delivery work");
                    answer=Some(result);
                    break;
                }
            }
            match mode {
                0=>{
                    assert!(matches!(answer,Some(Ok(Some(true)))));
                    assert!(donor.terminal_is_empty());
                    let PdfItem::Image {raster:Some(raster),..}=job.pdf_items.get(0).unwrap() else{panic!("missing DCT marker")};
                    assert!(matches!(raster.rgba,RasterStorage::PdfJpegStream) && !raster.reduced && raster.resource.is_none());
                    assert_eq!([raster.width,raster.height],[2481,3508]);
                    let header=job.current_pdf_jpeg().unwrap().header().unwrap();
                    assert_eq!(header.encoded_bytes,data.len());
                    job.pdf_section=PdfSection::ImageRgb;
                    for _ in 0..100_000 {
                        if caller.turn(TURN,|cx|job.advance_pdf_jpeg_output(cx)).unwrap().is_some(){continue}
                        let owner=job.fidelity.as_ref().unwrap().owners.pdf_jpeg.as_ref().unwrap();
                        assert!(owner.source_depth(job.pdf_primitive_cursor).unwrap()>0);
                        let count=owner.append_chunk(job.pdf_primitive_cursor,&mut job.output,&mut OutputWork(TURN)).unwrap();
                        if count==0 {break}
                        assert!(count <= 4096);
                        job.pdf_primitive_cursor+=count;
                    }
                    assert!(job.current_pdf_jpeg().unwrap().encoded_source_is_retired());
                    assert!(job.pdf_jpeg_output_demand(OUTPUT_BODY_BYTES).unwrap().is_none());
                    assert_eq!(job.output.0,data);
                    pdf(&folder,name,&format!("{header}"),&job.output.0);
                }
                1=>{
                    assert!(matches!(answer,Some(Ok(None))));
                    assert_eq!(addr,donor.original().unwrap().contiguous_at(0).unwrap().as_ptr());
                    assert!(data.iter().enumerate().all(|(i,&byte)|donor.original().unwrap().byte_at(i)==Some(byte)));
                }
                2=>{assert!(matches!(answer,Some(Err(_))));assert!(donor.terminal_is_empty());}
                3=>{assert!(answer.is_none());}
                _=>unreachable!(),
            }
        }
        let mut owner=job.fidelity.as_mut().unwrap().owners.pdf_jpeg.take().map(ControlledRetirement::retain);
        if let Some(owner)=owner.as_mut(){retire(&mut caller,owner);}
        retire(&mut caller,&mut donor);
        caller.retire(STOCK);
    }
    println!("Mounted JPEG dispatch/owner seams passed exact bytes, late close, fallback, cancellation and refusal.");
}

fn pdf(folder:&std::path::Path,name:&str,header:&str,data:&[u8]){
    use std::io::Write;
    let mut pdf=b"%PDF-1.4\n".to_vec();
    let mut offsets=vec![0];
    let mut add=|id,dictionary:&str,body:Option<&[u8]>|{
        offsets.push(pdf.len());
        writeln!(pdf,"{id} 0 obj").unwrap();
        write!(pdf,"{dictionary}").unwrap();
        if let Some(body)=body{pdf.extend_from_slice(b"\nstream\n");pdf.extend_from_slice(body);pdf.extend_from_slice(b"\nendstream");}
        pdf.extend_from_slice(b"\nendobj\n");
    };
    add(1,"<< /Type /Catalog /Pages 2 0 R >>",None);
    add(2,"<< /Type /Pages /Count 1 /Kids [3 0 R] >>",None);
    add(3,"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.2755905511812 841.8897637795276] /Resources << /XObject << /Original 4 0 R >> >> /Contents 6 0 R >>",None);
    add(4,header,Some(data));
    add(5,"null",None);
    let stream=b"q 595.2755905511812 0 0 841.8897637795276 0 0 cm /Original Do Q\n";
    add(6,&format!("<< /Length {} >>",stream.len()),Some(stream));
    let xref=pdf.len();
    write!(pdf,"xref\n0 {}\n0000000000 65535 f \n",offsets.len()).unwrap();
    for offset in &offsets[1..]{writeln!(pdf,"{offset:010} 00000 n ").unwrap();}
    write!(pdf,"trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",offsets.len()).unwrap();
    std::fs::write(folder.join(format!("isolated-{name}.pdf")),pdf).unwrap();
}

fn retire<T:semio_framework_value::RetireOwned>(caller:&mut OriginalJobFixtureCaller,owner:&mut ControlledRetirement<T>){
    for _ in 0..100_000{
        if owner.terminal_is_empty(){break}
        caller.retirement_turn(TURN,|cx|{let demand=owner.next_demand(8192)?;
            semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(8192,effect))}).unwrap();
    }
    assert!(owner.terminal_is_empty());
}
