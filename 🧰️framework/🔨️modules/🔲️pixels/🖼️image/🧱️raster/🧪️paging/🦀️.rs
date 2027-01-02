//! 🧪️ Paging preserves every RGBA sample, owner identity and funded progress.
use super::*;
use semio_framework_value::{RetainedCloneGrant,retirement::controlled::ControlledRetirement};

#[path="../../../../🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod effect;

fn fixture() -> RasterImage {
    let numbers: Vec<u32> = include_str!("paging-rgba.txt").split_whitespace().map(|value|value.parse().unwrap()).collect();
    let (width,height,multiplier,seed)=(numbers[0],numbers[1],numbers[2],numbers[3]);
    let pixels=(0..width*height*4).map(|offset| ((offset*multiplier+seed)%256) as u8).collect();
    RasterImage{width,height,pixels}
}

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64}
}

#[test]
fn raster_paging_quotes_each_turn_and_preserves_rgba() {
    let original=fixture();
    let mut donor=Some(original.clone());
    let pointer=donor.as_ref().unwrap().pixels.as_ptr();
    let denied=RetainedCloneGrant{maximum_items:0,..grant()};
    assert!(effect::with_effect(denied,65536,&mut None,|loan|RasterPagingJob::admit(&mut donor,loan)).unwrap().is_none());
    assert_eq!(donor.as_ref().unwrap().pixels.as_ptr(),pointer);
    let (job,receipt)=effect::with_effect(grant(),65536,&mut None,|loan|RasterPagingJob::admit(&mut donor,loan)).unwrap().unwrap();
    assert!(receipt.fits(grant())&&donor.is_none());
    let mut owner=ControlledRetirement::new(job).ok().unwrap();
    let job=owner.original_mut().unwrap();
    assert_eq!(job.source.pixels.as_ptr(),pointer);
    let initial=job.progress();
    let mut turns=0;
    while !job.progress().done {
        let (demand,work)=job.next_demand().unwrap();
        let before=job.progress();
        if demand.capacity_bytes==0 {
            let refused=effect::with_effect(grant(),work-1,&mut None,|loan|job.advance(loan)).unwrap();
            assert_eq!(refused,RetainedCloneProgress::default());
            assert_eq!(job.progress(),before);
        }
        let receipt=effect::with_effect(grant(),65536,&mut None,|loan|job.advance(loan)).unwrap();
        assert!(receipt.fits(grant())&&receipt.copied_items>0);
        turns+=1;
        assert!(turns<initial.total);
    }
    let (result,receipt)=effect::with_effect(grant(),65536,&mut None,|loan|job.take_result(loan)).unwrap().unwrap();
    assert!(receipt.fits(grant()));
    assert!(effect::with_effect(grant(),65536,&mut None,|loan|job.take_result(loan)).is_err());
    assert_eq!((result.width,result.height),(original.width,original.height));
    assert_eq!(result.samples.iter().flatten().copied().collect::<Vec<_>>(),original.pixels);
    retire(owner);
    retire(ControlledRetirement::new(result).ok().unwrap());
}

#[test]
fn malformed_raster_keeps_its_owner_and_partial_copy_can_retire() {
    let mut original=fixture();
    original.pixels.pop();
    let mut donor=Some(original);
    assert!(effect::with_effect(grant(),65536,&mut None,|loan|RasterPagingJob::admit(&mut donor,loan)).is_err());
    assert!(donor.is_some());
    donor=Some(fixture());
    let (job,_)=effect::with_effect(grant(),65536,&mut None,|loan|RasterPagingJob::admit(&mut donor,loan)).unwrap().unwrap();
    let mut owner=ControlledRetirement::new(job).ok().unwrap();
    let current=owner.original_mut().unwrap();
    for _ in 0..2 {
        effect::with_effect(grant(),65536,&mut None,|loan|current.advance(loan)).unwrap();
    }
    assert!(current.progress().completed>0&&!current.progress().done);
    retire(owner);
}

fn retire<T:semio_framework_value::RetireOwned>(mut owner:ControlledRetirement<T>) {
    for _ in 0..4096 {
        if owner.terminal_is_empty(){return}
        let body=65536;
        let quote=owner.next_demand(body).unwrap();
        let work=owner.next_computational_work(body).unwrap().max(1);
        let reservation=RetainedCloneGrant{maximum_items:128,maximum_copy_bytes:quote.copy_bytes,maximum_capacity_bytes:quote.capacity_bytes,maximum_release_bytes:quote.release_bytes,maximum_depth:quote.depth};
        effect::with_effect(reservation,work,&mut None,|loan|effect::settled(owner.step(body,loan)).result.unwrap());
    }
    panic!("Raster paging retirement did not finish");
}

#[test]
fn raster_paging_applies_all_eight_upright_transforms() {
    for row in include_str!("paging-orientation.txt").lines() {
        let nums=row.split_whitespace().map(|value|value.parse::<u8>().unwrap()).collect::<Vec<_>>();
        let mut donor=Some(RasterImage{width:2,height:3,pixels:(1..=6).flat_map(|value|[value,0,0,255]).collect()});
        let orientation=Orientation::from_exif(u16::from(nums[0])).unwrap();
        let (job,_)=effect::with_effect(grant(),65536,&mut None,|loan|RasterPagingJob::admit_oriented(&mut donor,orientation,loan)).unwrap().unwrap();
        let mut owner=ControlledRetirement::new(job).ok().unwrap();
        let job=owner.original_mut().unwrap();
        for _ in 0..16 {
            if job.result_available(){break}
            let (demand,work)=job.next_demand().unwrap();
            let quota=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes,..grant()};
            let receipt=effect::with_effect(quota,work,&mut None,|loan|job.advance(loan)).unwrap();
            assert!(receipt.fits(quota)&&receipt.copied_items>0);
        }
        let (paged,_)=effect::with_effect(grant(),65536,&mut None,|loan|job.take_result(loan)).unwrap().unwrap();
        assert_eq!((paged.width,paged.height),(u32::from(nums[1]),u32::from(nums[2])));
        assert_eq!(paged.samples.iter().map(|pixel|pixel[0]).collect::<Vec<_>>(),nums[3..]);
        retire(ControlledRetirement::new(paged).ok().unwrap());
        retire(owner);
    }
}
