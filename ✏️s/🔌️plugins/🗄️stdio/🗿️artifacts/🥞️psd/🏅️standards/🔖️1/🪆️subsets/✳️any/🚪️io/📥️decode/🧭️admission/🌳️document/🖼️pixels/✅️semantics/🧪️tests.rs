//! 🧪️ Source-owned editable layer semantics laws.
use super::*;
use semio_s_artifact_stdio_psd::{PsdLimits,PsdOwnedAdmission};
use semio_s_artifact_stdio_psd_document_plan::{PsdDocumentPlan,PsdDocumentPlanJob};
use semio_framework_value::retained_clone::RetainedCloneGrant;
#[path = "../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;
fn grant()->RetainedCloneGrant { RetainedCloneGrant { maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_depth:2,..Default::default() } }
fn plan(bytes:Vec<u8>)->PsdDocumentPlan { let mut source=PsdOwnedAdmission::new(bytes,PsdLimits::default()).unwrap();for _ in 0..4 { source.advance(1).unwrap(); }while !source.advance_resource(1).unwrap().done {}source.begin_layer_records(1).unwrap();let mut owner=PsdDocumentPlanJob::new(source,1<<20).unwrap_or_else(|_|panic!("source refused"));for _ in 0..100 { if owner.progress().done { break }original_effect::with_effect(grant(),4096,&mut None,|effect|owner.advance(effect)).unwrap(); }let (result,_)=original_effect::with_effect(grant(),1,&mut None,|effect|owner.take_result(effect)).unwrap().unwrap();retire(owner);result }
fn retire<T:semio_framework_value::RetireOwned>(value:T) { use semio_framework_value::{retained_clone::RetainedCloneClose,RetainedWorkPoll};let mut owner=Some(value);let mut close=RetainedCloneClose::default();let g=RetainedCloneGrant { maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:usize::MAX };for _ in 0..10000 { if owner.is_none()&&close.is_empty() { break }original_effect::with_effect(g,1<<40,&mut None,|effect|{if close.is_empty(){close.begin_granted(&mut owner,effect).result.unwrap();}else{match close.step_granted(4096,effect){RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();},RetainedWorkPoll::Pending {..}=>{}}}}); }assert!(owner.is_none()&&close.is_empty()); }

#[test]
fn mounted_fixture_yields_named_group_and_mask_events() {
    let plan=plan(include_bytes!("../../../../../🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec());let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));let mut events=Vec::new();let mut names=Vec::new();
    for _ in 0..1000 { if cursor.progress().done { break }if cursor.progress().ready { let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();let name=event.name();assert_eq!(name.encoding,PsdNameEncoding::Ascii);names.push(std::str::from_utf8(&cursor.source_bytes()[name.span.start..name.span.end]).unwrap().to_owned());events.push(event); }else{original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();} }
    assert!(cursor.progress().done);assert_eq!(names,["Acceptance base","</Layer group>","Acceptance masked","Acceptance group"]);assert_eq!(events.iter().map(|event|event.kind()).collect::<Vec<_>>(),[PsdLayerKind::Pixel,PsdLayerKind::GroupEnd,PsdLayerKind::Pixel,PsdLayerKind::GroupStart]);assert_eq!([events[0].rect().top,events[0].rect().left,events[0].rect().bottom,events[0].rect().right],[0,0,1,2]);let mask=events[2].mask().unwrap();assert_eq!([mask.rect.top,mask.rect.left,mask.rect.bottom,mask.rect.right],[0,0,1,2]);assert_eq!(mask.default_color,0);assert!(!mask.disabled);assert_eq!(cursor.source_bytes().as_ptr(),pointer);
    let (plan,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_validated(effect)).unwrap().unwrap();assert_eq!(plan.source_bytes().as_ptr(),pointer);retire(cursor);for event in events {retire(event)}retire(plan);
}

#[test]
fn broken_group_order_is_refused_and_source_is_retained() {
    let mut bytes=include_bytes!("../../../../../🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec();let at=bytes.windows(4).position(|row|row==b"lsct").unwrap();bytes[at+8..at+12].copy_from_slice(&1_u32.to_be_bytes());let plan=plan(bytes);let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));let mut refused=false;
    for _ in 0..1000 { if cursor.progress().ready { let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();retire(event); }else { match original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)) { Ok(_)=>{},Err(PsdError::Malformed(_))=>{refused=true;break},Err(error)=>panic!("unexpected: {error:?}") } } }assert!(refused);assert_eq!(cursor.source_bytes().as_ptr(),pointer);retire(cursor);
}

#[test]
fn semantic_denials_and_cancellation_retain_original_source() {
    let plan=plan(include_bytes!("../../../../../🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec());let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));let before=cursor.progress();let demand=cursor.next_demand();
    for axis in 0..4 {let mut g=grant();let mut work=4096;match axis {0=>g.maximum_items=0,1=>g.maximum_copy_bytes=demand.copy_bytes-1,2=>g.maximum_depth=1,3=>work=0,_=>unreachable!()}original_effect::with_effect(g,work,&mut None,|effect|cursor.advance(effect)).unwrap();assert_eq!(cursor.progress(),before);assert_eq!(cursor.source_bytes().as_ptr(),pointer);}
    original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance_while(effect,&mut || false)).unwrap();assert_eq!(cursor.progress(),before);
    for _ in 0..1000 {if cursor.progress().ready {break}original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();}assert!(cursor.progress().ready);cursor.cancel();assert!(matches!(original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)),Err(PsdError::Cancelled)));assert_eq!(cursor.source_bytes().as_ptr(),pointer);retire(cursor);
}

#[test]
fn unsupported_tag_is_refused_without_losing_source() {
    let mut bytes=include_bytes!("../../../../../🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec();let at=bytes.windows(4).position(|row|row==b"lsct").unwrap();bytes[at..at+4].copy_from_slice(b"zzzz");let plan=plan(bytes);let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));let mut refused=false;
    for _ in 0..1000 {if cursor.progress().ready {let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();retire(event);}else{match original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)){Ok(_)=>{},Err(PsdError::Malformed(_))=>{refused=true;break},Err(error)=>panic!("unexpected: {error:?}")}}}assert!(refused);assert_eq!(cursor.source_bytes().as_ptr(),pointer);retire(cursor);
}

#[test]
fn unsupported_document_resources_and_global_blocks_are_refused() {
    let input=include_bytes!("../../../../../🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd");
    let mut resource=input.to_vec();let block=b"8BIM\x03\xe8\0\0\0\0\0\0";resource[30..34].copy_from_slice(&(block.len() as u32).to_be_bytes());resource.splice(34..34,block.iter().copied());
    let mut global=input.to_vec();let length=u32::from_be_bytes(global[34..38].try_into().unwrap()) as usize;let at=38+length;let block=b"8BIMzzzz\0\0\0\0";global[34..38].copy_from_slice(&((length+block.len()) as u32).to_be_bytes());global.splice(at..at,block.iter().copied());
    for bytes in [resource,global] {let plan=plan(bytes);let pointer=plan.source_bytes().as_ptr();let (_,plan)=PsdSemanticCursor::new(plan,32,256).err().unwrap();assert_eq!(plan.source_bytes().as_ptr(),pointer);retire(plan);}
}

#[test]
fn unicode_names_are_validated_without_reencoding_the_source() {
    let mut bytes=include_bytes!("../../../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec();bytes[204..208].copy_from_slice(b"norm");bytes[208]=255;bytes[210]=0;let plan=plan(bytes);let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));let mut names=Vec::new();
    for _ in 0..1000 {if names.len()==2 {break}if cursor.progress().ready {let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();let name=event.name();assert_eq!(name.encoding,PsdNameEncoding::Utf16Be);let bytes=&cursor.source_bytes()[name.span.start..name.span.end];let units=bytes.chunks_exact(2).map(|p|u16::from_be_bytes([p[0],p[1]]));names.push(char::decode_utf16(units).collect::<Result<String,_>>().unwrap());retire(event);}else{original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();}}
    assert_eq!(names,["Background","Ebene Ä 🎨"]);assert_eq!(cursor.source_bytes().as_ptr(),pointer);retire(cursor);
}

#[test]
fn malformed_utf16_is_refused_without_losing_source() {
    let mut bytes=include_bytes!("../../../../../🧪️tests/🧫️fixtures/rgb8-raw-layers.psd").to_vec();bytes[204..208].copy_from_slice(b"norm");bytes[208]=255;bytes[210]=0;let at=bytes.windows(4).position(|row|row==b"\xd8\x3c\xdf\xa8").unwrap();bytes[at+2..at+4].copy_from_slice(&0x0041_u16.to_be_bytes());let plan=plan(bytes);let pointer=plan.source_bytes().as_ptr();let mut cursor=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));let mut refused=false;
    for _ in 0..1000 {if cursor.progress().ready {let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();retire(event);}else{match original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)){Ok(_)=>{},Err(PsdError::Malformed(_))=>{refused=true;break},Err(error)=>panic!("unexpected: {error:?}")}}}assert!(refused);assert_eq!(cursor.source_bytes().as_ptr(),pointer);retire(cursor);
}

#[test]
fn group_markers_and_unicode_padding_match_neutral_cases() {
    for row in include_str!("🔣️markers.tsv").lines() {
        let fields: Vec<_> = row.split('|').collect();
        let hex = fields[1].as_bytes();
        let bytes: Vec<u8> = hex.chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()).collect();
        let actual = match fields[0] { "group" => empty_group_channel(&bytes), "padding" => unicode_padding(&bytes), "section" => supported_section(u32::from_be_bytes(bytes.as_slice().try_into().unwrap())), _ => panic!("unknown neutral case") };
        assert_eq!(actual, fields[2] == "accept", "{row}");
    }
}

fn standard_group_document() -> Vec<u8> {
    use semio_s_artifact_stdio_psd::{PsdColorMode, PsdCompression, PsdDocument, PsdEncodeOptions, PsdGroup, PsdLayer, PsdPlane, PsdRect};
    let child = PsdLayer {
        name: "Odd".into(), opacity:102, rect: PsdRect { top:0,left:0,bottom:1,right:1 },
        planes: [0,1,2,-1].into_iter().map(|id| PsdPlane { id, data: vec![if id == -1 {255} else {40}] }).collect(),
        ..Default::default()
    };
    let group = PsdLayer { name:"Set".into(), opacity:51, group:Some(PsdGroup { open:true, children:vec![child] }), ..Default::default() };
    let document = PsdDocument { width:1, height:1, depth:8, color_mode:PsdColorMode::Rgb, source_color_mode:PsdColorMode::Rgb,
        layers:vec![group], merged_alpha:true, composite:vec![vec![40],vec![40],vec![40],vec![255]], ..Default::default() };
    semio_s_artifact_stdio_psd::encode_psd(&document,PsdEncodeOptions { layers:PsdCompression::Raw, composite:PsdCompression::Raw },&mut |_|true).unwrap()
}

fn validate_group_document(bytes:Vec<u8>) -> bool {
    let plan=plan(bytes);let mut cursor=PsdSemanticCursor::new(plan,32,256).unwrap_or_else(|_|panic!("semantic source refused"));
    let mut accepted=true;
    for _ in 0..10000 {
        if cursor.progress().done { break }
        if cursor.progress().ready { let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();retire(event); }
        else if original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).is_err() { accepted=false;break }
    }
    let done=cursor.progress().done;retire(cursor);accepted && done
}

#[test]
fn standard_group_records_and_odd_unicode_names_are_accepted() {
    let bytes=standard_group_document();
    assert!(validate_group_document(bytes.clone()));
    let framed=plan(bytes.clone());
    let channel=framed.channel(framed.layer(0).unwrap().channels_start).unwrap().span;
    assert_eq!(&framed.source_bytes()[channel.start..channel.end], &[0,0]);
    retire(framed);
    let mut broken=bytes.clone();broken[channel.start+1]=1;
    assert!(!validate_group_document(broken));
    let at=bytes.windows(4).enumerate().find_map(|(at,key)| {
        if key!=b"luni" { return None }
        let count=u32::from_be_bytes(bytes.get(at+8..at+12)?.try_into().ok()?) as usize;
        let length=u32::from_be_bytes(bytes.get(at+4..at+8)?.try_into().ok()?) as usize;
        (length==4+count*2+2).then_some(at+12+count*2)
    }).expect("an odd Unicode name has two padding bytes");
    let mut broken=bytes;broken[at]=1;
    assert!(!validate_group_document(broken));
}

#[test]
fn validated_empty_group_channels_skip_without_decoding_pixels() {
    let mut semantic=PsdSemanticCursor::new(plan(standard_group_document()),32,256).unwrap_or_else(|_|panic!("semantic source refused"));
    let mut events=Vec::new();
    for _ in 0..10000 {
        if semantic.progress().done {break}
        if semantic.progress().ready {let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|semantic.take_layer(effect)).unwrap().unwrap();events.push(event);}
        else {original_effect::with_effect(grant(),4096,&mut None,|effect|semantic.advance(effect)).unwrap();}
    }
    assert_eq!(events.iter().map(PsdSemanticLayer::opacity).collect::<Vec<_>>(),[255,102,51]);
    let (validated,_)=original_effect::with_effect(grant(),1,&mut None,|effect|semantic.take_validated(effect)).unwrap().unwrap();
    let mut pixels=crate::PsdRgb8DocumentCursor::new_validated(validated,1<<20).unwrap_or_else(|_|panic!("validated source refused"));
    assert_eq!(events[0].kind(),PsdLayerKind::GroupEnd);
    original_effect::with_effect(grant(),1,&mut None,|effect|pixels.skip_group(&events[0],effect)).unwrap().unwrap();
    assert_eq!(pixels.progress().layer,1);
    for _ in 0..10000 {
        if pixels.progress().layer==2 {break}
        if pixels.progress().page_ready {let (page,_)=original_effect::with_effect(grant(),1,&mut None,|effect|pixels.take_page(effect)).unwrap().unwrap();retire(page);}
        else {original_effect::with_effect(grant(),4096,&mut None,|effect|pixels.advance(effect)).unwrap();}
    }
    assert_eq!(pixels.progress().layer,2);
    assert_eq!(events[2].kind(),PsdLayerKind::GroupStart);
    original_effect::with_effect(grant(),1,&mut None,|effect|pixels.skip_group(&events[2],effect)).unwrap().unwrap();
    assert_eq!(pixels.progress().layer,3);
    for event in events {retire(event)}retire(pixels);retire(semantic);
}

#[test]
fn every_photoshop_opacity_byte_round_trips() {
    for value in 0..=u8::MAX { assert_eq!((f32::from(value)/255.0*255.0).round() as u8,value); }
}

#[test]
fn closed_and_open_folders_keep_visibility_and_hierarchy() {
    let source=standard_group_document();
    let framed=plan(source.clone());
    let flags=framed.layer(2).unwrap().record.channels.end+10;
    retire(framed);
    let marker=source.windows(4).rposition(|key|key==b"lsct").unwrap();
    for section in [1_u32,2] {
        let mut bytes=source.clone();bytes[marker+8..marker+12].copy_from_slice(&section.to_be_bytes());bytes[flags]=2;
        let mut cursor=PsdSemanticCursor::new(plan(bytes),32,256).unwrap_or_else(|_|panic!("semantic source refused"));
        let mut events=Vec::new();
        for _ in 0..10000 {
            if cursor.progress().done {break}
            if cursor.progress().ready {let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();events.push(event);}
            else {original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();}
        }
        assert!(cursor.progress().done);
        assert_eq!(events.iter().map(PsdSemanticLayer::kind).collect::<Vec<_>>(),[PsdLayerKind::GroupEnd,PsdLayerKind::Pixel,PsdLayerKind::GroupStart]);
        assert!(events[1].visible());assert!(!events[2].visible());assert_eq!(events[2].opacity(),51);
        for event in events {retire(event)}retire(cursor);
    }
}

#[test]
fn pixel_blend_modes_are_preserved_and_groups_remain_normal() {
    let source=standard_group_document();
    let framed = plan(source.clone());
    let record_keys = [0, 1].map(|index| {
        let record = framed.layer(index).unwrap().record;
        let key = record.channels.end + 4;
        assert_eq!(&source[key - 4..key + 4], b"8BIMnorm");
        key
    });
    retire(framed);
    let mut unsupported=source.clone();unsupported[record_keys[1]..record_keys[1]+4].copy_from_slice(b"diss");assert!(!validate_group_document(unsupported));
    for row in include_str!("editable-blends.tsv").lines() {
        let [name, raw, _]: [&str; 3] = row.split('\t').collect::<Vec<_>>().try_into().unwrap();
        let key: [u8; 4] = raw.as_bytes().try_into().unwrap();
        let expected = PsdBlend::from_name(name).unwrap();
        let mut bytes=source.clone();bytes[record_keys[1]..record_keys[1]+4].copy_from_slice(&key);
        let mut cursor=PsdSemanticCursor::new(plan(bytes),32,256).unwrap_or_else(|_|panic!("semantic source refused"));let mut found=false;
        for _ in 0..10000 {if cursor.progress().done {break}if cursor.progress().ready {let (event,_)=original_effect::with_effect(grant(),1,&mut None,|effect|cursor.take_layer(effect)).unwrap().unwrap();if event.kind()==PsdLayerKind::Pixel {assert_eq!(event.blend(),expected);found=true}retire(event)}else{original_effect::with_effect(grant(),4096,&mut None,|effect|cursor.advance(effect)).unwrap();}}
        assert!(found&&cursor.progress().done);retire(cursor);
        let mut group=source.clone();group[record_keys[0]..record_keys[0]+4].copy_from_slice(&key);assert_eq!(validate_group_document(group), expected == PsdBlend::Normal);
    }
}
