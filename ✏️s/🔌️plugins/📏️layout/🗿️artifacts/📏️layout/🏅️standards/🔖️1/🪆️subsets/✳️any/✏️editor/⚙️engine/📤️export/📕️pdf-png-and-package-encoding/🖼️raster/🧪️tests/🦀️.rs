//! 🧪️ Shared PDF raster plane and small-grant laws.
use super::*;
use crate::output::OutputWork;
use crate::test_oracle::{layout_export_fixture_caller,LAYOUT_EXPORT_FIXTURE_TURN,LAYOUT_EXPORT_FIXTURE_STOCK};
fn operation()->semio_framework_job::Operation{semio_framework_job::Operation::new(semio_framework_job::OperationId(1965),semio_framework_job::RevisionId(1),semio_framework_job::Generation(3),7)}

#[test]
fn pdf_raster_portable_planes_are_bounded_and_lossless() {
    let corpus: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📕️pdf/🔣️.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let width = case["width"].as_u64().unwrap() as u32; let height = case["height"].as_u64().unwrap() as u32;
        let rgba: Vec<_> = case["rgba"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
        for (plane, key) in [(RasterPlane::Rgb, "rgb"), (RasterPlane::Alpha, "alpha")] {
            let expected: Vec<_> = case[key].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
            for limit in [1,2,3,4096]{let operation=operation();let mut caller=layout_export_fixture_caller(operation,operation.generation);let mut result=Vec::new();let mut target=[0u8;4096];loop{let count=caller.turn(LAYOUT_EXPORT_FIXTURE_TURN,|cx|{let mut work=OutputWork::new(cx.retained_grant());let(count,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||raster_chunk(width,height,&rgba,plane,result.len(),&mut target[..limit],1,&mut work));let count=count.map_err(crate::Fault::from)?;assert_eq!(physical.requested_bytes,0);assert_eq!(physical.released_bytes,0);assert!(!physical.overflowed);assert_eq!(work.receipt().copied_bytes,if count==0{0}else{count+std::mem::size_of::<usize>()*3});cx.consume_retained(work.receipt())?;Ok(count)}).unwrap();if count==0{break;}assert!(count<=limit);result.extend_from_slice(&target[..count]);}assert_eq!(result,expected);caller.retire(LAYOUT_EXPORT_FIXTURE_STOCK);}
        }
    }
    for case in corpus["refusals"].as_array().unwrap() { let rgba: Vec<_> = case["rgba"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect(); assert!(raster_chunk(case["width"].as_u64().unwrap() as u32, case["height"].as_u64().unwrap() as u32, &rgba, RasterPlane::Rgb,0,&mut[0u8;1],1,&mut OutputWork::new(LAYOUT_EXPORT_FIXTURE_TURN)).is_err()); }
}
#[test]fn original_raster_undergrants_preserve_caller_scratch_and_source(){let rgba=[1u8,2,3,4];let mut target=[77u8;1];for grant in [semio_framework_value::RetainedCloneGrant{maximum_items:0,..LAYOUT_EXPORT_FIXTURE_TURN},semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:std::mem::size_of::<usize>()*3,..LAYOUT_EXPORT_FIXTURE_TURN},semio_framework_value::RetainedCloneGrant{maximum_depth:0,..LAYOUT_EXPORT_FIXTURE_TURN}]{let mut work=OutputWork::new(grant);assert!(raster_chunk(1,1,&rgba,RasterPlane::Rgb,0,&mut target,1,&mut work).is_err());assert_eq!(target,[77]);assert_eq!(rgba,[1,2,3,4]);assert_eq!(work.receipt(),Default::default());}}


#[test]
fn original_paged_raster_planes_cross_the_source_page_with_paid_depth() {
    let corpus: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📕️pdf/integration.json")).unwrap();
    let recipe = &corpus["image"];
    let width = recipe["width"].as_u64().unwrap() as u32;
    let height = recipe["height"].as_u64().unwrap() as u32;
    let pattern: Vec<[u8; 4]> = recipe["pattern"].as_array().unwrap().iter().map(|pixel| {
        std::array::from_fn(|channel| pixel[channel].as_u64().unwrap() as u8)
    }).collect();
    let pixel_count = width as usize * height as usize;
    let source = semio_framework_pixels::PagedRaster {
        width, height, samples: pattern.iter().copied().cycle().take(pixel_count).collect(),
    };
    let seam = source.samples.contiguous_at(0).unwrap().len();
    assert!(seam > 2 && seam + 2 < pixel_count);
    let read_depth = |index: usize| source.samples.next_get_depth_demand(index / 4).unwrap();
    for (plane, channels) in [(RasterPlane::Rgb, &[0, 1, 2][..]), (RasterPlane::Alpha, &[3][..])] {
        let start = (seam - 2) * channels.len();
        let length = channels.len() * 4;
        let depth = read_depth(plane.rgba_offset(start)).max(read_depth(plane.rgba_offset(start + length - 1)));
        let mut target = [77; 12];
        let mut denied = OutputWork::new(semio_framework_value::RetainedCloneGrant { maximum_depth: depth - 1, ..LAYOUT_EXPORT_FIXTURE_TURN });
        assert!(raster_chunk(width, height, &source, plane, start, &mut target[..length], depth, &mut denied).is_err());
        assert_eq!(target, [77; 12]);
        let mut work = OutputWork::new(LAYOUT_EXPORT_FIXTURE_TURN);
        assert_eq!(raster_chunk(width, height, &source, plane, start, &mut target[..length], depth, &mut work).unwrap(), length);
        let expected: Vec<u8> = (seam - 2..seam + 2).flat_map(|pixel| { let sample = pattern[pixel % pattern.len()]; channels.iter().map(move |&channel| sample[channel]) }).collect();
        assert_eq!(&target[..length], expected.as_slice());
    }
    crate::test_oracle::close_original_fixture(source);
}
