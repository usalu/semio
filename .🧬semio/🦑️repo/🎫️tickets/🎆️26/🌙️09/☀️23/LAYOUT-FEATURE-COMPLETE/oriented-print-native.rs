// 🧪️ Compares exact paged JPEG orientation and the live Layout no-copy raster view.
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_pixels_jpeg::{JpegDecodeJob,JpegPagedLimits};
use semio_framework_pixels_raster::{Orientation,PagedRaster};
use semio_framework_value::{RetainedCloneGrant,paged::PagedBytes,retirement::controlled::ControlledRetirement};
use std::path::PathBuf;

const STOCK: RetainedCloneGrant=RetainedCloneGrant {maximum_copy_bytes: usize::MAX/4, maximum_capacity_bytes: usize::MAX/4,
    maximum_release_bytes: usize::MAX/4, maximum_items: usize::MAX/4, maximum_depth:64};
const TURN: RetainedCloneGrant=RetainedCloneGrant {maximum_copy_bytes:64<<10,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_items:256,maximum_depth:64};
const CAP:usize=64<<20;

struct PdfRaster {width:u32,height:u32,rgba:RasterStorage,reduced:bool,resource:Option<usize>}
enum RasterStorage {Paged(PagedRaster),Oriented(orientation_view::UprightRaster)}

pub(crate) fn verify() {
    let dir=PathBuf::from(std::env::args_os().nth(1).unwrap());
    for (index,line) in std::fs::read_to_string(dir.join("cases.tsv")).unwrap().lines().enumerate() {
        let fields:Vec<_>=line.split(char::from(9)).collect();
        let data=std::fs::read(dir.join(format!("{}.jpg",fields[0]))).unwrap();
        let mut donor=ControlledRetirement::retain(PagedBytes::<CAP>::try_from_slice(&data).unwrap());
        let mut caller=OriginalJobFixtureCaller::admit(OperationId(7311+index as u64),Generation(1),STOCK,semio_framework_job::default_now_us,u64::MAX,u64::MAX);
        let limits=JpegPagedLimits{max_pixels:1<<20,max_bytes:CAP,max_segments:256,max_working_bytes:16<<20};
        let decoder=caller.turn(TURN, |cx| {
            let (result,performed)=cx.with_original_effect(TURN,|_,effect|JpegDecodeJob::admit_paged(&mut donor,limits,effect))?.unwrap();
            cx.consume_work(performed);
            let (decoder,receipt)=result.unwrap().unwrap();
            cx.consume_retained(receipt)?;
            Ok(decoder)
        }).unwrap();
        let mut owner=ControlledRetirement::retain(decoder);
        assert!(donor.terminal_is_empty());
        for _ in 0..100_000 {
            let alive=owner.original_mut().unwrap();
            if alive.progress().done{break}
            caller.turn(TURN,|cx|{
                let (result,performed)=cx.with_original_effect(TURN,|_,effect|alive.advance(effect))?.unwrap();
                cx.consume_work(performed);
                cx.consume_retained(result.unwrap().1)?;
                Ok(())
            }).unwrap();
        }
        let alive=owner.original_mut().unwrap();
        assert_eq!(alive.paged_orientation(),Orientation::from_exif(fields[1].parse().unwrap()).unwrap());
        let raster=caller.turn(TURN,|cx|{
            let (result,performed)=cx.with_original_effect(TURN,|_,effect|alive.take_paged_result(effect))?.unwrap();
            cx.consume_work(performed);
            let (image,receipt)=result.unwrap().unwrap();
            cx.consume_retained(receipt)?;
            Ok(image)
        }).unwrap();
        let expected=[fields[2].parse::<u32>().unwrap(),fields[3].parse::<u32>().unwrap()];
        let first = raster.samples.get(0).unwrap().as_ptr();
        let orientation=Orientation::from_exif(fields[1].parse().unwrap()).unwrap();
        let raster=orientation_view::decoded_raster(raster,orientation);
        assert_eq!([raster.width,raster.height],expected);
        assert!(!raster.reduced&&raster.resource.is_none());
        let mut output=Vec::new();
        let raw=match raster.rgba {
            RasterStorage::Paged(stored)=>{
                assert_eq!(stored.samples.get(0).unwrap().as_ptr(),first);
                output.extend(stored.samples.iter().flat_map(|pixel|pixel.iter()).copied());
                stored
            }
            RasterStorage::Oriented(view)=>{
                assert_eq!(view.image.samples.get(0).unwrap().as_ptr(),first);
                for i in 0..(expected[0]*expected[1]) as usize{output.extend_from_slice(&view.pixel(i).unwrap());}
                view.image
            }
        };
        std::fs::write(dir.join(format!("{}.upright.rgba",fields[0])),output).unwrap();
        retire(&mut caller,&mut ControlledRetirement::retain(raw));
        retire(&mut caller,&mut owner);
        caller.retire(STOCK);
    }
    println!("Actual paid JPEG codec and Layout raster view preserved all orientation samples and exact backing.");
}
fn retire<T:semio_framework_value::RetireOwned>(caller:&mut OriginalJobFixtureCaller,owner:&mut ControlledRetirement<T>){
    for _ in 0..100_000{
        if owner.terminal_is_empty(){break}
        caller.retirement_turn(TURN,|cx|{let demand=owner.next_demand(8192)?;
            semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(8192,effect))}).unwrap();
    }
    assert!(owner.terminal_is_empty());
}
