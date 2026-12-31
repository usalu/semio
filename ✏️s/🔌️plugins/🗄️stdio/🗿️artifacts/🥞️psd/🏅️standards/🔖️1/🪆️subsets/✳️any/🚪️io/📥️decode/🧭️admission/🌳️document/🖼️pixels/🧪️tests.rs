//! 🧪️ Funded multi-layer Raw pixel-page laws.
use super::*;
use semio_s_artifact_stdio_psd::{PsdLimits,PsdOwnedAdmission};
use semio_s_artifact_stdio_psd_document_plan::{PsdDocumentPlan,PsdDocumentPlanJob};
use semio_framework_value::retained_clone::RetainedCloneGrant;
#[path = "../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items:256,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4,..Default::default() } }
fn plan(bytes:Vec<u8>) -> PsdDocumentPlan {
    let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap();for _ in 0..4 { source.advance(1).unwrap(); }while !source.advance_resource(1).unwrap().done {}source.begin_layer_records(1).unwrap();
    let mut owner=PsdDocumentPlanJob::new(source,1<<20).unwrap_or_else(|_|panic!("source refused"));
    for _ in 0..100 { if owner.progress().done { break }original_effect::with_effect(grant(),4096,&mut None,|effect|owner.advance(effect)).unwrap(); }
    let (result,_)=original_effect::with_effect(grant(),1,&mut None,|effect|owner.take_result(effect)).unwrap().unwrap();retire(owner);result
}
fn retire<T:semio_framework_value::RetireOwned>(value:T) {
    use semio_framework_value::{retained_clone::RetainedCloneClose,RetainedWorkPoll};let mut owner=Some(value);let mut close=RetainedCloneClose::default();
    let g=RetainedCloneGrant { maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:usize::MAX };
    for _ in 0..10000 { if owner.is_none()&&close.is_empty() { break }original_effect::with_effect(g,1<<40,&mut None,|effect|{if close.is_empty(){close.begin_granted(&mut owner,effect).result.unwrap();}else{match close.step_granted(4096,effect){RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},RetainedWorkPoll::Pending {..}=>{}}}}); }assert!(owner.is_none()&&close.is_empty());
}
fn unhex(s:&str)->Vec<u8>{s.as_bytes().chunks_exact(2).map(|p|u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()).collect()}

#[test]
fn neutral_rgb8_layers_and_mask_move_as_paid_pages() {
    for bytes in [include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-raw-layers-synthetic.psb").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-rle-layers-synthetic.psd").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-rle-layers-synthetic.psb").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-mixed-layers-synthetic.psd").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-mixed-layers-synthetic.psb").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-zip-layers-synthetic.psd").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-zip-layers-synthetic.psb").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-predicted-layers-synthetic.psd").as_slice(),include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-predicted-layers-synthetic.psb").as_slice()] {
        let plan=plan(bytes.to_vec());let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdRgb8DocumentCursor::new_unvalidated(plan,1<<20).unwrap_or_else(|_|panic!("plan refused"));
        let mut pixels=[Vec::new(),Vec::new(),Vec::new()];let mut masks=[Vec::new(),Vec::new(),Vec::new()];
        for _ in 0..3000 {
            if cursor.progress().done { break }
            if cursor.progress().page_ready { let page_pointer=cursor.page_bytes().as_ptr(); let (page,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_page(effect)).unwrap().unwrap();assert_eq!(page.pixels.as_ptr(),page_pointer);let target=match page.kind { PsdLayerPageKind::Pixels=>&mut pixels[page.layer],PsdLayerPageKind::Mask=>&mut masks[page.layer] };assert_eq!(page.offset,target.len()/if page.kind==PsdLayerPageKind::Pixels { 4 } else { 1 });target.extend_from_slice(&page.pixels);retire(page); }
            else { original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap(); }
        }
        assert!(cursor.progress().done);assert_eq!(cursor.source_bytes().as_ptr(),pointer);
        for row in include_str!("../../../../🧪️tests/🧫️fixtures/editable-raw-layers.txt").lines(){let f:Vec<_>=row.split('|').collect();let i:usize=f[0].parse().unwrap();assert_eq!(pixels[i],unhex(f[6]));assert_eq!(masks[i],unhex(f[8]));}
        let (plan,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_plan(effect)).unwrap().unwrap();assert_eq!(plan.source_bytes().as_ptr(),pointer);retire(cursor);retire(plan);
    }
}

#[test]
fn denial_checkpoint_and_cancellation_keep_original_custody() {
    let plan=plan(include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec());let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdRgb8DocumentCursor::new_unvalidated(plan,1<<20).unwrap_or_else(|_|panic!("plan refused"));let before=cursor.progress();
    let mut denied=grant();denied.maximum_items=0;original_effect::with_effect(denied,4096,&mut None,|effect|cursor.advance(effect)).unwrap();assert_eq!(cursor.progress(),before);original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance_while(effect,&mut || false)).unwrap();assert_eq!(cursor.progress(),before);
    for _ in 0..100 { if cursor.progress().page_ready { break }let before=cursor.progress();let bytes=cursor.page_bytes().to_vec();let demand=cursor.next_demand();
        for axis in 0..5 { let mut g=grant();let mut work=4096;match axis { 0=>g.maximum_items=0,1 if demand.copy_bytes>0=>g.maximum_copy_bytes=demand.copy_bytes-1,2 if demand.capacity_bytes>0=>g.maximum_capacity_bytes=demand.capacity_bytes-1,3=>g.maximum_depth=1,4=>work=0,_=>continue }let mut actual=None;original_effect::with_effect(g,work,&mut actual,|effect|cursor.advance(effect)).unwrap();assert_eq!(cursor.progress(),before);assert_eq!(cursor.page_bytes(),bytes);assert_eq!(actual,None);assert_eq!(cursor.source_bytes().as_ptr(),pointer); }
        original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();
    }assert!(cursor.progress().page_ready);cursor.cancel();assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_page(effect)),Err(PsdError::Cancelled)));assert_eq!(cursor.source_bytes().as_ptr(),pointer);retire(cursor);
}

#[test]
fn unknown_compression_is_refused_without_losing_source() {
    let mut bytes=include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec();bytes[396..398].copy_from_slice(&4_u16.to_be_bytes());let plan=plan(bytes);let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdRgb8DocumentCursor::new_unvalidated(plan,1<<20).unwrap_or_else(|_|panic!("plan refused"));
    let mut refused=false;for _ in 0..100 { match original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)) { Ok(_)=>{},Err(PsdError::UnsupportedCompression(4))=>{refused=true;break},Err(error)=>panic!("unexpected: {error:?}") } }assert!(refused);assert_eq!(cursor.source_bytes().as_ptr(),pointer);retire(cursor);
}

#[test]
fn neutral_packbits_rows_resume_one_action_at_a_time() {
    for row in include_str!("../../../../🧪️tests/🧫️fixtures/layer-packbits-stream.txt").lines() {
        let fields:Vec<_>=row.split('|').collect();let width:usize=fields[1].parse().unwrap();let height:usize=fields[2].parse().unwrap();let source=unhex(fields[3]);let mut plane=RlePlane::new(PsdSourceSpan { start:0,end:source.len() },width,height,2).unwrap();let mut scratch=Vec::with_capacity(1);let mut output=Vec::new();
        for _ in 0..height { plane.start_row(&source).unwrap();for _ in 0..100 { if !plane.active() { break }if let Some(value)=plane.step(&source,&mut scratch).unwrap() { output.push(value); } }assert!(!plane.active()); }assert_eq!(output,unhex(fields[4]));retire(plane);
    }
}

#[test]
fn validated_group_fixture_emits_pixel_and_mask_pages() {
    let plan=plan(include_bytes!("../../../../🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec());let pointer=plan.source_bytes().as_ptr();let mut semantics=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));let mut events=Vec::new();
    for _ in 0..1000 { if semantics.progress().done { break }if semantics.progress().ready { let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|semantics.take_layer(effect)).unwrap().unwrap();events.push(event); }else{original_effect::with_effect(grant(),4096,&mut None,|effect|semantics.advance(effect)).unwrap();} }
    assert!(semantics.progress().done);let (validated,_)=original_effect::with_effect(grant(),1,&mut None,|effect|semantics.take_validated(effect)).unwrap().unwrap();retire(semantics);let mut cursor=PsdRgb8DocumentCursor::new_validated(validated,1<<20).unwrap_or_else(|_|panic!("validated source refused"));let mut pixels=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];let mut masks=[Vec::new(),Vec::new(),Vec::new(),Vec::new()];
    for _ in 0..1000 { if cursor.progress().done { break }let index=cursor.progress().layer;if cursor.progress().phase==0 && index<events.len() && events[index].kind()!=PsdLayerKind::Pixel { assert!(original_effect::with_effect(grant(),1,&mut None,|effect|cursor.skip_group(&events[index],effect)).unwrap().is_some()); }else if cursor.progress().page_ready {let (page,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_page(effect)).unwrap().unwrap();match page.kind {PsdLayerPageKind::Pixels=>pixels[page.layer].extend_from_slice(&page.pixels),PsdLayerPageKind::Mask=>masks[page.layer].extend_from_slice(&page.pixels)}retire(page);}else{original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();} }
    assert!(cursor.progress().done);for line in include_str!("../../../../🧪️tests/🧫️fixtures/mounted-editable-layers.txt").lines(){let f:Vec<_>=line.split('|').collect();let i:usize=f[0].parse().unwrap();assert_eq!(pixels[i],unhex(f[3]));assert_eq!(masks[i],unhex(f[4]));}assert_eq!(cursor.source_bytes().as_ptr(),pointer);let (plan,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_plan(effect)).unwrap().unwrap();retire(cursor);for event in events {retire(event)}retire(plan);
}

fn validated_fixture()->(PsdValidatedPlan,Vec<PsdSemanticLayer>) {
    let plan=plan(include_bytes!("../../../../🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec());let mut cursor=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));let mut events=Vec::new();for _ in 0..1000 {if cursor.progress().done {break}if cursor.progress().ready {let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();events.push(event);}else{original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();}}assert!(cursor.progress().done);let (validated,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_validated(effect)).unwrap().unwrap();retire(cursor);(validated,events)
}

#[test]
fn group_skip_refuses_a_foreign_validation_stream() {
    let (a,events_a)=validated_fixture();let (b,events_b)=validated_fixture();let mut cursor=PsdRgb8DocumentCursor::new_validated(a,1<<20).unwrap_or_else(|_|panic!("validated source refused"));
    for _ in 0..1000 {if cursor.progress().layer==1&&cursor.progress().phase==0 {break}if cursor.progress().page_ready {let (page,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_page(effect)).unwrap().unwrap();retire(page);}else{original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();}}
    let before=cursor.progress();assert_eq!(before.layer,1);assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|effect|cursor.skip_group(&events_b[1],effect)),Err(PsdError::Malformed(_))));assert_eq!(cursor.progress(),before);assert!(original_effect::with_effect(grant(),1,&mut None,|effect|cursor.skip_group(&events_a[1],effect)).unwrap().is_some());retire(cursor);retire(b);for event in events_a.into_iter().chain(events_b){retire(event)}
}

#[test]
fn malformed_packbits_row_keeps_private_page_and_source() {
    let mut bytes=include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-rle-layers-synthetic.psd").to_vec();bytes[406]=127;let plan=plan(bytes);let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdRgb8DocumentCursor::new_unvalidated(plan,1<<20).unwrap_or_else(|_|panic!("plan refused"));let mut refused=false;
    for _ in 0..3000 {match original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)){Ok(progress)=>assert!(!progress.0.page_ready),Err(PsdError::Malformed(_))=>{refused=true;break},Err(error)=>panic!("unexpected: {error:?}")}}assert!(refused);assert_eq!(cursor.source_bytes().as_ptr(),pointer);assert!(!cursor.progress().page_ready);retire(cursor);
}

#[test]
fn packbits_repeat_runs_cross_output_page_boundaries() {
    for row in include_str!("../../../../🧪️tests/🧫️fixtures/layer-rle-page-boundary.csv").lines().skip(1) {
        let values:Vec<usize>=row.split(',').map(|value|value.parse().unwrap()).collect();let width=values[0];assert_eq!(values[1],1);assert_eq!(values[2],PAGE_PIXELS);
        let mut channel_data=Vec::new();for colour in &values[3..6] {let mut packed=Vec::new();for _ in 0..width/128 {packed.extend_from_slice(&[129,*colour as u8]);}let tail=width%128;if tail>0 {packed.push((tail-1) as u8);packed.extend(std::iter::repeat_n(*colour as u8,tail));}let mut channel=vec![0,1];channel.extend_from_slice(&(packed.len() as u16).to_be_bytes());channel.extend_from_slice(&packed);channel_data.push(channel);}
        let mut record=Vec::new();for n in [0_i32,0,1,width as i32] {record.extend_from_slice(&n.to_be_bytes());}record.extend_from_slice(&3_u16.to_be_bytes());for (id,data) in channel_data.iter().enumerate(){record.extend_from_slice(&(id as i16).to_be_bytes());record.extend_from_slice(&(data.len() as u32).to_be_bytes());}record.extend_from_slice(b"8BIMnorm");record.extend_from_slice(&[255,0,0,0]);let extra=b"\0\0\0\0\0\0\0\0\x04wide\0\0\0";record.extend_from_slice(&(extra.len() as u32).to_be_bytes());record.extend_from_slice(extra);
        let mut info=1_i16.to_be_bytes().to_vec();info.extend_from_slice(&record);for channel in channel_data {info.extend_from_slice(&channel)}if info.len()%2!=0{info.push(0)}let mut section=(info.len() as u32).to_be_bytes().to_vec();section.extend_from_slice(&info);section.extend_from_slice(&[0;4]);let input=include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd");let mut bytes=input[..34].to_vec();bytes[14..18].copy_from_slice(&1_u32.to_be_bytes());bytes[18..22].copy_from_slice(&(width as u32).to_be_bytes());bytes.extend_from_slice(&(section.len() as u32).to_be_bytes());bytes.extend_from_slice(&section);bytes.extend_from_slice(&[0;2]);bytes.resize(bytes.len()+width*3,0);
        let plan=plan(bytes);let mut cursor=PsdRgb8DocumentCursor::new_unvalidated(plan,1<<20).unwrap_or_else(|_|panic!("plan refused"));let mut output=Vec::new();let mut offsets=Vec::new();for _ in 0..3000 {if cursor.progress().done {break}if cursor.progress().page_ready {let (page,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_page(effect)).unwrap().unwrap();offsets.push(page.offset);output.extend_from_slice(&page.pixels);retire(page);}else{original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();}}
        assert!(cursor.progress().done);assert_eq!(offsets.len(),values[7]);assert_eq!(offsets,[0,1024,2048]);assert_eq!(output.len(),width*4);for pixel in output.chunks_exact(4){assert_eq!(pixel,[values[3] as u8,values[4] as u8,values[5] as u8,values[6] as u8]);}retire(cursor);
    }
}

#[test]
fn corrupt_zip_checksum_is_refused_before_page_transfer() {
    let mut bytes=include_bytes!("../../../../🧪️tests/🧫️fixtures/rgb8-zip-layers-synthetic.psd").to_vec();let probe=plan(bytes.clone());let span=probe.channel(0).unwrap().span;retire(probe);bytes[span.end-1]^=1;let owner=plan(bytes);let pointer=owner.source_bytes().as_ptr();let mut cursor=PsdRgb8DocumentCursor::new_unvalidated(owner,1<<20).unwrap_or_else(|_|panic!("plan refused"));let mut refused=false;
    for _ in 0..3000 {match original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)){Ok((progress,_))=>assert!(!progress.page_ready),Err(PsdError::Malformed(_))=>{refused=true;break},Err(error)=>panic!("unexpected: {error:?}")}}assert!(refused);assert_eq!(cursor.source_bytes().as_ptr(),pointer);retire(cursor);
}
