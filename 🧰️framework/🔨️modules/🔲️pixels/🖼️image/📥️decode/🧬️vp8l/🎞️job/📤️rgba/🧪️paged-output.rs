//! 🧪️ The page sink preserves donor and overlapping-copy custody.
use super::*;
use semio_framework_value::{retained_clone::AuthoringWallet, retirement::controlled::ControlledRetirement, RetainedCloneGrant};

#[test]
fn paged_output_matches_overlap_fixture_and_keeps_denied_donor() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️output.json")).unwrap();
    let row = &fixture["overlap"];
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    let mut image = semio_framework_pixels_raster::PagedRaster::default(); image.width = 4; image.height = 1;
    {
        let (mut output, _) = wallet.run(grant, 1, |effect| PagedRasterOutput::admit(&mut image, 4, effect)).unwrap().unwrap().output.unwrap().unwrap();
        let mut pixel = Some([23,0,67,255]);
        let work = output.work_demand(None).unwrap(); assert!(work <= 64);
        assert!(wallet.run(grant, work - 1, |effect| output.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().is_none());
        assert_eq!(pixel, Some([23,0,67,255])); assert_eq!(output.written(), 0);
        assert!(wallet.run(grant, work, |effect| output.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().is_some());
        assert_eq!(pixel, Some([23,0,67,255])); assert_eq!(output.written(), 0);
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        assert!(wallet.run(denied, output.work_demand(None).unwrap(), |effect| output.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap().is_none());
        assert_eq!(pixel, Some([23,0,67,255])); assert_eq!(output.written(), 0);
        while pixel.is_some() { let work = output.work_demand(None).unwrap(); wallet.run(grant, work, |effect| output.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap(); }
        for _ in 0..3 { let before = output.written(); while output.written() == before { let work = output.work_demand(Some(1)).unwrap(); wallet.run(grant, work, |effect| output.copy_one(1, effect)).unwrap().unwrap().output.unwrap(); } }
        assert!(output.complete());
    }
    assert_eq!(serde_json::json!(image.samples.iter().copied().collect::<Vec<_>>()), row["rgba_row"]);
    let mut owner = ControlledRetirement::retain(image);
    for _ in 0..10000 { if owner.terminal_is_empty() { break; } let d = owner.next_demand(1_000_000).unwrap(); let work = owner.next_computational_work(1_000_000).unwrap().max(1); let close = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }; let (turn, _) = wallet.run_settled(close, work, |effect| owner.step(1_000_000, effect)).unwrap().unwrap(); turn.result.unwrap(); }
    assert!(owner.terminal_is_empty());
}

#[test]
fn raster_backing_denial_preserves_second_page_donor() {
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    let mut image = semio_framework_pixels_raster::PagedRaster::default(); image.width = 1025; image.height = 1;
    {
        let (mut output, _) = wallet.run(grant, 1, |effect| PagedRasterOutput::admit(&mut image, 1025, effect)).unwrap().unwrap().output.unwrap().unwrap();
        for _ in 0..1024 { let mut pixel = Some([1,2,3,4]); while pixel.is_some() { let work = output.work_demand(None).unwrap(); wallet.run(grant, work, |effect| output.append(&mut pixel, effect)).unwrap().unwrap().output.unwrap(); } }
        let mut last = Some([5,6,7,8]);
        let work = output.work_demand(None).unwrap(); assert!(work <= 64);
        assert!(wallet.run(grant, work, |effect| output.append(&mut last, effect)).unwrap().unwrap().output.unwrap().is_some());
        assert_eq!(last, Some([5,6,7,8]));
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        assert!(wallet.run(denied, output.work_demand(None).unwrap(), |effect| output.append(&mut last, effect)).unwrap().unwrap().output.unwrap().is_none());
        assert_eq!(last, Some([5,6,7,8])); assert_eq!(output.written(), 1024);
        while last.is_some() { let work = output.work_demand(None).unwrap(); wallet.run(grant, work, |effect| output.append(&mut last, effect)).unwrap().unwrap().output.unwrap(); }
        assert!(output.complete());
    }
    assert_eq!(image.samples.get(1023), Some(&[1,2,3,4])); assert_eq!(image.samples.get(1024), Some(&[5,6,7,8]));
    let mut owner = ControlledRetirement::retain(image);
    for _ in 0..10000 { if owner.terminal_is_empty() { break; } let d = owner.next_demand(1_000_000).unwrap(); let work = owner.next_computational_work(1_000_000).unwrap().max(1); let close = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }; let (turn, _) = wallet.run_settled(close, work, |effect| owner.step(1_000_000, effect)).unwrap().unwrap(); turn.result.unwrap(); }
    assert!(owner.terminal_is_empty());
}

#[test]
fn paged_literal_backreference_and_raster_are_one_funded_pipeline() {
    use semio_framework_value::paged::PagedBytes;
    use crate::{entropy::{LiteralFeatures, PagedVp8lLiteralCursor, output::paged::PagedVp8lOutputStore}, huffman::Vp8lHuffman};
    fn tree<'a>(lengths: &'a [u8], grant: RetainedCloneGrant, wallet: &mut AuthoringWallet) -> Vp8lHuffman<'a> {
        let (mut value, _) = wallet.run(grant, size_of::<Vp8lHuffman<'_>>() as u64, |effect| Vp8lHuffman::admit(lengths, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        while !value.ready() { wallet.run(grant, 2, |effect| value.advance(false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); } value
    }
    let payload = [0x2f,3,0,0,0,0,8,0x12,0xfa,0xcf,0xd6,0x8b,0x0e,0xf5,0x3f,0x05];
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️output.json")).unwrap();
    let mut bytes = vec![0u8; 4112]; bytes[4094..4110].copy_from_slice(&payload);
    let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 32768, maximum_capacity_bytes: 32768, maximum_release_bytes: 32768, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(grant, 1_000_000);
    let mut image = semio_framework_pixels_raster::PagedRaster::default(); image.width = 4; image.height = 1;
    {
        let mut green=[0u8;280]; green[0]=1; green[258]=1; let mut red=[0u8;256]; red[23]=1; let mut blue=[0u8;256]; blue[67]=1; let mut alpha=[0u8;256]; alpha[255]=1; let mut distance=[0u8;40]; distance[1]=1;
        let g=tree(&green,grant,&mut wallet); let r=tree(&red,grant,&mut wallet); let b=tree(&blue,grant,&mut wallet); let a=tree(&alpha,grant,&mut wallet); let d=tree(&distance,grant,&mut wallet); let trees=[&g,&r,&b,&a,&d];
        let start=4094*8+121; let features=LiteralFeatures{transforms:false,cache_bits:0,meta_groups:1};
        let (mut literal,_) = wallet.run(grant,1,|effect|PagedVp8lLiteralCursor::admit(&source,start,start+2,trees,4,1,4,features,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let (mut output,_) = wallet.run(grant,1,|effect|PagedRasterOutput::admit(&mut image,4,effect)).unwrap().unwrap().output.unwrap().unwrap();
        let (mut store,_) = wallet.run(grant,1,|effect|PagedVp8lOutputStore::admit(&mut literal,&mut output,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let denied=RetainedCloneGrant{maximum_depth:1,..grant}; let work=store.work_demand().unwrap();
        assert!(wallet.run(denied,work,|effect|store.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert_eq!(store.written(),0);
        assert!(matches!(wallet.run(grant,work,|effect|store.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(crate::entropy::output::OutputError::Cancelled)));
        assert_eq!(store.written(),0);
        for _ in 0..10000 { if store.complete() { break; } let work=store.work_demand().unwrap(); let turn=wallet.run(grant,work,|effect|store.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); assert_eq!(turn.failure,None); }
        assert!(store.complete());
    }
    assert_eq!(serde_json::json!(image.samples.iter().copied().collect::<Vec<_>>()), fixture["overlap"]["rgba_row"]);
    let mut raster = ControlledRetirement::retain(image);
    for _ in 0..10000 { if raster.terminal_is_empty() { break; } let d=raster.next_demand(1_000_000).unwrap(); let work=raster.next_computational_work(1_000_000).unwrap().max(1); let close=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}; let (turn,_)=wallet.run_settled(close,work,|effect|raster.step(1_000_000,effect)).unwrap().unwrap(); turn.result.unwrap(); } assert!(raster.terminal_is_empty());
    while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
}

#[test]
fn paged_lossless_fixture_decodes_from_riff_to_raster() {
    use semio_framework_value::paged::PagedBytes;
    use crate::{paged_prelude::PagedWebpPreludeJob, huffman::{Vp8lHuffman, description::PagedHuffmanDescription}, entropy::{LiteralFeatures, PagedVp8lLiteralCursor, output::paged::PagedVp8lOutputStore}};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../📦️container/paged-webp.json")).unwrap();
    let hex=fixture["bytes_hex"].as_str().unwrap(); let bytes: Vec<u8>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
    let mut source=PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
    let grant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64};
    let mut wallet=AuthoringWallet::new(grant,100_000_000);
    let mut image=semio_framework_pixels_raster::PagedRaster::default(); image.width=4; image.height=1;
    {
        let (mut prelude,_) = wallet.run(grant,2,|effect|PagedWebpPreludeJob::admit(&source,4,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        for _ in 0..10000 { if prelude.outcome().is_some() { break; } let work=prelude.work_demand(); wallet.run(grant,work,|effect|prelude.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
        let info=prelude.outcome().unwrap().unwrap(); assert_eq!((info.header.width,info.header.height),(4,1)); assert_eq!(info.cache_bits,0); assert!(!info.subtract_green);
        let mut next=info.next_bit; let end=info.payload_end*8; let mut rosters=[vec![0u8;280],vec![0u8;256],vec![0u8;256],vec![0u8;256],vec![0u8;40]]; let mut trees:Vec<Vp8lHuffman<'static>>=Vec::new();
        for roster in &mut rosters {
            let birth=size_of::<PagedHuffmanDescription<'_,'_,8192>>() as u64;
            let (mut description,_) = wallet.run(grant,birth,|effect|PagedHuffmanDescription::admit(&source,next,end,roster,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            for _ in 0..100000 { if description.outcome().is_some() { break; } let (_,_,work,_)=description.next_demand().unwrap(); wallet.run(grant,work,|effect|description.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            assert!(description.outcome().unwrap().is_ok()); let mut slot=Some(description);
            let ((tree,after),_) = wallet.run(grant,65536,|effect|PagedHuffmanDescription::finish(&mut slot,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); next=after; trees.push(tree);
        }
        let refs=[&trees[0],&trees[1],&trees[2],&trees[3],&trees[4]]; let features=LiteralFeatures{transforms:false,cache_bits:0,meta_groups:1};
        let (mut literal,_) = wallet.run(grant,1,|effect|PagedVp8lLiteralCursor::admit(&source,next,end,refs,4,1,4,features,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        let (mut target,_) = wallet.run(grant,1,|effect|PagedRasterOutput::admit(&mut image,4,effect)).unwrap().unwrap().output.unwrap().unwrap();
        let (mut output,_) = wallet.run(grant,1,|effect|PagedVp8lOutputStore::admit(&mut literal,&mut target,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
        for _ in 0..100000 { if output.complete() { break; } let work=output.work_demand().unwrap(); let turn=wallet.run(grant,work,|effect|output.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); assert_eq!(turn.failure,None); }
        assert!(output.complete());
    }
    assert_eq!(serde_json::json!(image.samples.iter().copied().collect::<Vec<_>>()),fixture["rgba_row"]);
    let mut raster=ControlledRetirement::retain(image);
    for _ in 0..10000 { if raster.terminal_is_empty() { break; } let d=raster.next_demand(1_000_000).unwrap(); let work=raster.next_computational_work(1_000_000).unwrap().max(1); let close=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}; let (turn,_)=wallet.run_settled(close,work,|effect|raster.step(1_000_000,effect)).unwrap().unwrap(); turn.result.unwrap(); } assert!(raster.terminal_is_empty());
    while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
}

#[test]
fn paged_subtract_green_matches_neutral_and_denies_depth() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../../🧪️tests/🔣️subtract-green.json")).unwrap();
    let grant=RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64};
    let mut wallet=AuthoringWallet::new(grant,1_000_000); let mut image=semio_framework_pixels_raster::PagedRaster::default(); image.width=2; image.height=1;
    {
        let (mut output,_) = wallet.run(grant,1,|effect|PagedRasterOutput::admit(&mut image,2,effect)).unwrap().unwrap().output.unwrap().unwrap();
        for row in fixture["valid"].as_array().unwrap() { let bytes: Vec<u8>=serde_json::from_value(row["encoded_rgba"].clone()).unwrap(); let mut pixel=Some(bytes.try_into().unwrap()); while pixel.is_some() { let work=output.work_demand(None).unwrap(); wallet.run(grant,work,|effect|output.append(&mut pixel,effect)).unwrap().unwrap().output.unwrap(); } }
    }
    {
        let (mut inverse,_) = wallet.run(grant,1,|effect|PagedSubtractGreen::admit(&mut image,effect)).unwrap().unwrap().output.unwrap().unwrap();
        let denied=RetainedCloneGrant{maximum_depth:0,..grant}; let work=inverse.work_demand().unwrap();
        assert!(wallet.run(denied,work,|effect|inverse.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none());
        assert_eq!(inverse.position(),0);
        assert!(matches!(wallet.run(grant,work,|effect|inverse.advance(true,effect)).unwrap().unwrap().output.unwrap(),Err(crate::subtract_green::SubtractGreenError::Cancelled)));
        while !inverse.complete() { let work=inverse.work_demand().unwrap(); wallet.run(grant,work,|effect|inverse.advance(false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
    }
    for (index,row) in fixture["valid"].as_array().unwrap().iter().enumerate() { assert_eq!(serde_json::json!(image.samples.get(index).unwrap()),row["rgba"]); }
    let mut owner=ControlledRetirement::retain(image);
    for _ in 0..10000 { if owner.terminal_is_empty() { break; } let d=owner.next_demand(1_000_000).unwrap(); let work=owner.next_computational_work(1_000_000).unwrap().max(1); let close=RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}; let (turn,_)=wallet.run_settled(close,work,|effect|owner.step(1_000_000,effect)).unwrap().unwrap(); turn.result.unwrap(); } assert!(owner.terminal_is_empty());
}
