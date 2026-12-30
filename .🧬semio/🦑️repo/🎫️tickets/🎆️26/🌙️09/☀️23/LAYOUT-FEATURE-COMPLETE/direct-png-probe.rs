// 🪪️ Exercises live direct PNG gates and the decoded orientation fallback with actual pages.
fn prove_direct_png_orientation(folder:&std::path::Path) {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{ByteReadSource,RetainedCloneGrant};
    let grant=RetainedCloneGrant {maximum_copy_bytes:64<<10,maximum_capacity_bytes:128<<10,maximum_release_bytes:128<<10,maximum_items:256,maximum_depth:64};
    let stock=RetainedCloneGrant {maximum_copy_bytes:usize::MAX/4,maximum_capacity_bytes:usize::MAX/4,maximum_release_bytes:usize::MAX/4,maximum_items:usize::MAX/4,maximum_depth:64};
    let cases=[
        ("png-plain",LayoutExportKind::Png,false,0),
        ("png-plain",LayoutExportKind::Pdf,false,0),
        ("png-plain",LayoutExportKind::Png,true,0),
        ("png-plain",LayoutExportKind::Pdf,true,0),
        ("png-exif-before",LayoutExportKind::Png,false,1),
        ("png-exif-after",LayoutExportKind::Pdf,false,1),
        ("png-exif-after",LayoutExportKind::Png,true,1),
        ("png-exif-bad-crc",LayoutExportKind::Pdf,false,2),
        ("png-exif-after",LayoutExportKind::Png,false,3)];
    for (ordinal,(name,kind,bundled,mode)) in cases.into_iter().enumerate() {
        let data=std::fs::read(folder.join(format!("{name}.png"))).unwrap();
        let mut donor=OriginalDonor::retain(PagedBytes::try_from_slice(&data).unwrap());
        let addr=donor.original().unwrap().contiguous_at(0).unwrap().as_ptr();
        let mut caller=OriginalJobFixtureCaller::admit(OperationId(7311+ordinal as u64),Generation(1),stock,semio_framework_job::default_now_us,u64::MAX,u64::MAX);
        let mut job=LayoutExportJob {
            fidelity: Some(Fidelity {item:0, owners: ImageOwners { pdf_png_stream: None, png_forward: None, direct_png_witness: None },
                prepared:false,deferred_pdf_images:0,direct_png_fallback:None,shapes:vec![]}),
            pdf_items:PdfItems((0..if bundled{2}else{1}).map(|link|PdfItem::Image{link:Some(link),raster:None,width:80.0,height:48.0}).collect()),
            pdf_section:PdfSection::Other,pdf_item_cursor:0,image_budget:reduce::ImageBudget,stage:ExportStage::Encode,request:Some(Request{kind}),
            raster_scale:1.0,png_row_section:PngRowSection::Initialize,png_shape_cursor:0,page_zip:PageZipState::default(),encode_cursor:0,
            active_page:0,page_dimensions:[(80,48);2],
        };
        let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};
        assert_eq!(caller.turn(denied,|cx|job.deliver_direct_png_witness(PagedRasterFormat::Png,&mut donor,cx)).unwrap(),Some(false));
        assert!(donor.original_is_untouched());
        let mut outcome=None;
        for step in 0..10_000 {
            if mode==3&&step==6 {
                caller.cancel().cancel_now();
                assert_eq!(caller.turn(grant,|cx|job.deliver_direct_png_witness(PagedRasterFormat::Png,&mut donor,cx)).unwrap(),Some(false));
                break;
            }
            let turn=caller.turn(grant,|cx|job.deliver_direct_png_witness(PagedRasterFormat::Png,&mut donor,cx));
            if !matches!(turn,Ok(Some(false))) {outcome=Some(turn);break}
        }
        let state=job.fidelity.as_mut().unwrap();
        match mode {
            0=>{
                assert!(matches!(outcome,Some(Ok(Some(true)))));
                assert!(state.owners.direct_png_witness.is_none());
                if bundled {
                    assert!(state.owners.pdf_png_stream.is_none()&&state.owners.png_forward.is_none());
                    let PdfItem::Image{raster:Some(raster),..}=job.pdf_items.get(0).unwrap() else{panic!("missing deferred PNG marker")};
                    let expected=if kind==LayoutExportKind::Pdf {matches!(raster.rgba,RasterStorage::PdfPngStream)}
                        else {matches!(raster.rgba,RasterStorage::PngRowReplay)};
                    assert!(expected && (raster.width,raster.height)==(80,48) && raster.resource.is_none() && !raster.reduced);
                    assert_eq!(donor.original().unwrap().contiguous_at(0).unwrap().as_ptr(),addr);
                } else {
                    assert!(donor.terminal_is_empty());
                    if let Some(stream) = state.owners.png_forward.as_mut() {
                        for row in 0..48 {
                            for _ in 0..4000 { if caller.turn(grant, |cx|stream.advance(row,false,cx)).unwrap().is_none(){break} }
                            let at = stream.sample(12,row).unwrap().map(|channel|(channel*255.0).round() as u8);
                            let want = if row < 24 {[189,33,56,255]} else {[27,83,205,255]};
                            if row != 23 && row != 24 { assert_eq!(at,want); }
                        }
                        for _ in 0..4000 { if caller.turn(grant, |cx|stream.advance(47,true,cx)).unwrap().is_none(){break} }
                        assert!(stream.is_retired());
                    } else {
                        let stream = state.owners.pdf_png_stream.as_mut().unwrap();
                        for alpha in [false,true] {
                            let mut total=0;
                            for _ in 0..10_000 {
                                if !stream.chunk().is_empty() {
                                    if total == 0 { assert_eq!(stream.chunk()[0], if alpha {255} else {189}); }
                                    total+=stream.chunk().len();
                                    stream.consume_chunk();
                                } else if stream.plane_complete(alpha) { break; }
                                else { caller.turn(grant, |cx|stream.advance(alpha,cx)).unwrap(); }
                            }
                            assert_eq!(total,80*48*if alpha{1}else{3});
                            assert!(stream.plane_complete(alpha));
                        }
                    }
                }
            }
            1=>{
                assert!(matches!(outcome,Some(Ok(None))));
                assert!(state.owners.direct_png_witness.is_none());
                assert_eq!(donor.original().unwrap().contiguous_at(0).unwrap().as_ptr(),addr);
                assert!(data.iter().enumerate().all(|(i,&byte)|donor.original().unwrap().byte_at(i)==Some(byte)));
                verify_paged_png(folder,name,&mut caller,&mut donor,grant);
            }
            2=>{assert!(matches!(outcome,Some(Err(_))));assert!(donor.terminal_is_empty());}
            3=>{assert!(outcome.is_none()&&donor.terminal_is_empty());}
            _=>unreachable!(),
        }
        if let Some(owner)=state.owners.direct_png_witness.take(){retire(&mut caller,&mut ControlledRetirement::retain(owner),grant);}
        if let Some(owner)=state.owners.pdf_png_stream.take(){retire(&mut caller,&mut ControlledRetirement::retain(owner),grant);}
        if let Some(owner)=state.owners.png_forward.take(){retire(&mut caller,&mut ControlledRetirement::retain(owner),grant);}
        retire(&mut caller,&mut donor,grant);
        caller.retire(stock);
    }
    println!("Actual direct PNG witness verified before/after IDAT, intact source return, single and deferred output, corrupt CRC, and cancellation.");
}

fn verify_paged_png(folder:&std::path::Path,name:&str,caller:&mut semio_framework_job::OriginalJobFixtureCaller,
    donor:&mut OriginalDonor, grant:semio_framework_value::RetainedCloneGrant) {
    let decoder=caller.turn(grant,|cx|{
        let (result,work)=cx.with_original_effect(grant,|_,effect|pdf_stream::Decoder::admit_paged_raster(donor,pdf_stream::row_limits(),effect))?.unwrap();
        cx.consume_work(work);
        let (decoder,receipt)=result.unwrap().unwrap();
        cx.consume_retained(receipt)?;
        Ok(decoder)
    }).unwrap();
    let mut owner=ControlledRetirement::retain(decoder);
    for _ in 0..150_000 {
        let active=owner.original_mut().unwrap();
        if active.progress().done{break}
        caller.turn(grant,|cx|{let (result,work)=cx.with_original_effect(grant,|_,effect|active.advance(effect))?.unwrap();cx.consume_work(work);
            cx.consume_retained(result.unwrap().1)?;
            Ok(())}).unwrap();
    }
    let active=owner.original_mut().unwrap();
    assert!(active.progress().done && active.output_orientation()==Orientation::Rotate90);
    let sample=caller.turn(grant,|cx|{
        let (sample,work)=cx.with_original_effect(grant,|_,effect|{
            assert!(effect.performed(1).unwrap());
            active.take_paged_result(grant)
        })?.unwrap();
        cx.consume_work(work);
        let (sample,receipt)=sample.unwrap().unwrap();
        cx.consume_retained(receipt)?;
        Ok(sample)
    }).unwrap();
    let raster=raster_orientation::decoded_raster(sample,Orientation::Rotate90);
    assert_eq!([raster.width,raster.height],[48,80]);
    let RasterStorage::Oriented(view)=raster.rgba else{panic!("missing upright PNG view")};
    let mut pixels=Vec::new();
    for index in 0..48*80 { pixels.extend_from_slice(&view.pixel(index).unwrap()); }
    std::fs::write(folder.join(format!("{name}.upright.rgba")),pixels).unwrap();
    retire(caller,&mut ControlledRetirement::retain(view.image),grant);
    retire(caller,&mut owner,grant);
}
