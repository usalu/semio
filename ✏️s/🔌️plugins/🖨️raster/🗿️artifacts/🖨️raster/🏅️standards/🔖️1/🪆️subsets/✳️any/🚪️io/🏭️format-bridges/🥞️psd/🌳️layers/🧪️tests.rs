//! 🧪️ Photoshop group placement, native insert order, and retained work laws.
use super::*;
use semio_framework_value::retained_clone::RetainedCloneGrant;

#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs"]
mod original_effect;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1, maximum_copy_bytes: 4096,
        maximum_depth: 4, ..Default::default()
    }
}

fn event(value: &str) -> RasterPsdLayerEvent {
    match value {
        "P" => RasterPsdLayerEvent::Pixel,
        "E" => RasterPsdLayerEvent::GroupEnd,
        "S" => RasterPsdLayerEvent::GroupStart,
        _ => panic!("unknown Photoshop event"),
    }
}

#[test]
fn psd_plane_projection_orders_native_insertions_with_parent_first() {
    for case in include_str!("🔣️.txt").lines() {
        let f: Vec<_> = case.split('|').collect();
        let events: Vec<_> = f[1].split(',').map(event).collect();
        let mut layout = RasterPsdLayerProjection::new(events.len(),f[0].parse().unwrap()).unwrap();
        let mut actual = Vec::new();
        for (index, kind) in events.into_iter().enumerate().rev() {
            assert_eq!(layout.next_ordinal(),Some(index));
            let small = RetainedCloneGrant { maximum_copy_bytes:0,..grant() };
            assert!(original_effect::with_effect(small,1,&mut None,|effect|layout.advance(index,kind,effect)).unwrap().is_none());
            assert_eq!(layout.next_ordinal(),Some(index));
            let (step,receipt)=original_effect::with_effect(grant(),1,&mut None,|effect|layout.advance(index,kind,effect)).unwrap().unwrap();
            assert_eq!(receipt.copied_items,1);
            if let Some(place)=step {
                let parent=place.parent.map_or("-".to_owned(),|parent|parent.to_string());
                actual.push(format!("{index}:{parent}:{}",place.index));
            }
        }
        assert!(layout.is_complete());
        assert_eq!(actual.join(","),f[2]);
    }
}

#[test]
fn psd_plane_projection_refuses_bad_source_order_without_advancing() {
    let mut layout=RasterPsdLayerProjection::new(1,0).unwrap();
    for (ordinal,kind) in [(1,event("P")),(0,event("E")),(0,event("S"))] {
        assert!(original_effect::with_effect(grant(),1,&mut None,|effect|layout.advance(ordinal,kind,effect)).is_err());
        assert_eq!(layout.next_ordinal(),Some(0));
    }
    assert!(original_effect::with_effect(grant(),0,&mut None,|effect|layout.advance(0,event("P"),effect)).unwrap().is_none());
    layout.cancel();
    assert!(original_effect::with_effect(grant(),1,&mut None,|effect|layout.advance(0,event("P"),effect)).is_err());
    assert!(!layout.is_complete());
}

#[test]
fn psd_plane_projection_uses_native_create_layer_with_a_checked_parent_binding() {
    let placement = RasterPsdLayerPlacement { ordinal:2, parent:Some(3), index:0, kind:RasterPsdLayerEvent::Pixel };
    let canvas = RasterCanvas::centered(9,7);
    let bounds = PsdRect { top:1, left:-2, bottom:4, right:3 };
    let (width,height,transform) = raster_psd_pixel_frame(canvas,bounds).unwrap();
    assert_eq!((width,height),(5,3));
    assert_eq!((transform.x,transform.y),(canvas.x + 0.5,canvas.y + 2.5));
    let node = Box::new(RasterLayerNode::Pixel {
        id:"masked".into(), name:"Masked pixels".into(), visible:true, locked:false, clipping:false, alpha_locked:false,
        opacity:1.0, blend_mode:semio_s_artifact_raster_raster_model::RasterBlendMode::Normal,
        transform, mask:None, width:Some(width), height:Some(height), image_key:Some("pixels".into()),
        content:None, style:None,
    });
    let original = node.as_ref() as *const RasterLayerNode;
    let Err(refusal) = placement.into_create_layer(Some((4,"foreign".into())),node) else { panic!("foreign semantic parent") };
    assert_eq!(refusal.layer.as_ref() as *const RasterLayerNode,original);
    let mutation = placement.into_create_layer(Some((3,"group".into())),refusal.layer).unwrap_or_else(|_|panic!("valid parent"));
    let RasterMutation::CreateLayer(created) = &mutation else { panic!("native layer mutation required") };
    assert_eq!(created.parent_id.as_deref(),Some("group"));
    assert_eq!(created.index,0);
    assert_eq!(created.layer.as_ref() as *const RasterLayerNode,original);
    semio_s_artifact_raster_raster_mutations::retire_raster_mutation(mutation);
}

#[test]
fn psd_plane_native_layer_keeps_the_admitted_mask_and_named_parent() {
    use crate::{RasterPsdEditableAdmission,RasterPsdEditableLimits,RasterPsdSource,RasterPsdSourceWork};
    let original=include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/mounted-editable-synthetic.psd").to_vec();
    let mut framed=semio_s_artifact_stdio_psd::PsdOwnedAdmission::new(original,semio_s_artifact_stdio_psd::PsdLimits::default()).unwrap();
    for _ in 0..4 {framed.advance(1).unwrap();} while !framed.advance_resource(1).unwrap().done {} framed.begin_layer_records(1).unwrap();
    let mut offsets=Vec::new();for _ in 0..4 {offsets.push(framed.advance_layer_record(1).unwrap().record.unwrap().channels.end+8);}
    let mut bytes=framed.into_bytes();bytes[offsets[2]]=102;bytes[offsets[3]]=51;
    let mut source=RasterPsdSourceWork::new(bytes,4096);
    let funded=RetainedCloneGrant {maximum_items:16,maximum_capacity_bytes:1<<20,..grant()};
    for _ in 0..64 {
        if source.layer_count().is_some() {break}
        original_effect::with_effect(funded,4096,&mut None,|effect|source.advance(effect)).unwrap();
    }
    let (RasterPsdSource::Editable { source:original,records },_)=original_effect::with_effect(funded,4096,&mut None,|effect|source.take(effect)).unwrap().unwrap() else {panic!("editable native input")};
    let mut admission=RasterPsdEditableAdmission::new(original,records,RasterPsdEditableLimits {
        metadata_bytes:1<<20,decoded_bytes:1<<20,depth:32,name_units:256,
    }).unwrap_or_else(|_|panic!("original input must enter the plan"));
    for _ in 0..1024 {
        if admission.progress().done {break}
        original_effect::with_effect(funded,4096,&mut None,|effect|admission.advance(effect)).unwrap();
    }
    let (document,_)=original_effect::with_effect(funded,4096,&mut None,|effect|admission.take_result(effect)).unwrap().unwrap();
    let event=document.event(2).unwrap();
    let placement=RasterPsdLayerPlacement {ordinal:2,parent:Some(3),index:0,kind:RasterPsdLayerEvent::Pixel};
    let names=RasterPsdLayerNames {
        id:"layer-2".into(), name:"Acceptance masked".into(), parent:Some((3,"group-3".into())),
        image:Some("pixels-2".into()), mask:Some("mask-2".into()),
    };
    let mut layer=RasterPsdLayerWork::new(event,placement,RasterCanvas::centered(2,1),names)
        .unwrap_or_else(|_|panic!("valid imported pixel layer"));
    let mut output=None;
    let short=RetainedCloneGrant {maximum_capacity_bytes:0,..funded};
    let denied=original_effect::with_effect(short,1,&mut None,|effect|layer.advance(&mut output,effect)).unwrap();
    assert_eq!(denied.retained_capacity_bytes,0);
    assert!(output.is_none());
    let receipt=original_effect::with_effect(funded,1,&mut None,|effect|layer.advance(&mut output,effect)).unwrap();
    assert_eq!(receipt.retained_capacity_bytes,size_of::<RasterLayerNode>());
    let mutation=output.unwrap();
    let RasterMutation::CreateLayer(created)=&mutation else {panic!("native layer mutation")};
    assert_eq!(created.parent_id.as_deref(),Some("group-3"));
    let RasterLayerNode::Pixel {name,visible,opacity,width,height,image_key,mask,..}=created.layer.as_ref() else {panic!("editable PSD pixel layer")};
    assert_eq!(name,"Acceptance masked");
    assert!(*visible);
    assert_eq!(*opacity,f32::from(102_u8)/255.0);
    assert_eq!((*width,*height),(Some(2),Some(1)));
    assert_eq!(image_key.as_deref(),Some("pixels-2"));
    let mask=mask.as_ref().unwrap();
    assert_eq!(mask.image_key.as_deref(),Some("mask-2"));
    assert!(mask.enabled && mask.linked && !mask.invert);
    semio_s_artifact_raster_raster_mutations::retire_raster_mutation(mutation);
    let placement=RasterPsdLayerPlacement {ordinal:3,parent:None,index:0,kind:RasterPsdLayerEvent::GroupStart};
    let names=RasterPsdLayerNames {id:"group".into(),name:"Group".into(),parent:None,image:None,mask:None};
    let mut group=RasterPsdLayerWork::new(document.event(3).unwrap(),placement,RasterCanvas::centered(2,1),names).unwrap_or_else(|_|panic!("valid group"));
    let mut output=None;original_effect::with_effect(funded,1,&mut None,|effect|group.advance(&mut output,effect)).unwrap();
    let mutation=output.unwrap();let RasterMutation::CreateLayer(created)=&mutation else {panic!("native group")};
    let RasterLayerNode::Group {opacity,..}=created.layer.as_ref() else {panic!("group expected")};
    assert_eq!(*opacity,f32::from(51_u8)/255.0);
    semio_s_artifact_raster_raster_mutations::retire_raster_mutation(mutation);
    for value in [semio_s_artifact_raster_raster_model::retire_raster_value_cold(document),semio_s_artifact_raster_raster_model::retire_raster_value_cold(admission)] {
        value.unwrap();
    }
}
