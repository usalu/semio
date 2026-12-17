/// 🧪️ Exercises the actual Draw writer from a prepared image-scene fixture.
#[cfg(test)]
mod witness {
    use super::*;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{PagedList, RetainedCloneGrant};
    use semio_framework_value_testing_allocator::observe_retirement_allocations;
    use svgwriter::{SvgWriteJob, SvgWriteLimits};

    pub(super) fn plan(width:u32,height:u32)->(DocumentScenePlan,std::sync::Arc<PagedRaster>){
        let rows=(0..height).flat_map(|y|(0..width).map(move |x|[x as u8,y as u8,(x^y) as u8,255]));
        let image=std::sync::Arc::new(PagedRaster {width,height,samples:PagedList::try_from_iter(rows).unwrap()});
        (DocumentScenePlan {
            assets: vec![Asset{id:"raster".into(),image:image.clone()}],
            nodes: vec![Node{id:"image".into(),groups:vec![],transform:[1.,0.,0.,1.,0.,0.],
                opacity:1.,blend_mode:"normal".into(),visible:true,
                content:DocumentSceneContent::Image{asset:"raster".into(),width:f64::from(width),height:f64::from(height)}}],
        },image)
    }

    pub(super) fn limits(w:u32,h:u32)->SvgWriteLimits{
        SvgWriteLimits{view_box:[0.,0.,w.into(),h.into()],max_output_bytes:1<<24,max_work:1000000000}
    }

    fn export(width:u32,height:u32, fuel:usize, original:bool)->Vec<u8>{
        let (plan,image)=plan(width,height);
        let sample=image.samples.get(0).unwrap() as *const [u8;4];
        let mut job=SvgWriteJob::new(plan,limits(width,height));
        let stock=RetainedCloneGrant{maximum_items:1<<27,maximum_copy_bytes:1<<31,
            maximum_capacity_bytes:1<<29,maximum_release_bytes:1<<29,maximum_depth:256};
        let turn=RetainedCloneGrant{maximum_items:560,maximum_copy_bytes:1_048_274,
            maximum_capacity_bytes:25_165_824,maximum_release_bytes:1_032_192,maximum_depth:64};
        let mut previous=0;
        let mut turns=0;
        if original{
            let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(1),stock,||Some(0),u64::MAX,1<<31);
            for _ in 0..250_000{
                let progress=caller.bare_turn(turn,|cx| cx.with_original_work_loan(fuel as u64,u64::MAX,|cx|{
                    let before=cx.fuel_remaining();
                    let progress=job.advance_original(cx).unwrap();
                    assert!(before-cx.fuel_remaining()<=fuel as u64);
                    Ok(progress)
                })).unwrap();
                turns+=1;
                assert!(progress.work>=previous && progress.work-previous<=fuel as u64);
                previous=progress.work;
                if progress.done{break;}
            }
            caller.retire_exact();
        }else{
            for _ in 0..250_000{
                let progress=job.advance(fuel).unwrap();
                turns+=1;
                assert!(progress.work>=previous && progress.work-previous<=fuel as u64);
                previous=progress.work;
                if progress.done{break;}
            }
        }
        let bytes:Vec<_>=job.result().unwrap().iter().flatten().copied().collect();
        let (closed,pages)=job.into_retirement();
        byte_writer::physical_close(closed);
        byte_writer::physical_close(pages.unwrap());
        assert_eq!(std::sync::Arc::strong_count(&image),1);
        assert_eq!(image.samples.get(0).unwrap() as *const [u8;4],sample);
        byte_writer::physical_close(retirement::PagedRasterLease(image));
        eprintln!("SVG {width}×{height}, {fuel} Work/turn, original={original}: {turns} turns, {previous} Work, {} bytes",bytes.len());
        bytes
    }

    #[test]
    fn original_caller_exports_real_medium_raster(){
        let (probe, heap)=observe_retirement_allocations(||vec![0u8;64]);
        assert!(heap.0>=probe.len());
        drop(probe);
        let baseline=export(384,384,4096,false);
        let actual=export(384,384,512,true);
        assert_eq!(actual,baseline);
        std::fs::write("SVG_WRITER_OUTPUT/medium.svg",actual).unwrap();
    }

    #[test]
    fn single_work_original_and_standalone_export_same_image(){
        assert_eq!(export(19,17,1,true),export(19,17,1024,false));
    }
}
