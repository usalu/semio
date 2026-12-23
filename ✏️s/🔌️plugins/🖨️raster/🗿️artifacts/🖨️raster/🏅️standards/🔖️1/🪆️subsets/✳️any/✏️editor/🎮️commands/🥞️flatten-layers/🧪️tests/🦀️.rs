//! 🥞️ Original flattening preserves exact rendered pixels, placement, spare assets and inverse history.
use semio_s_artifact_raster_raster_model::{RasterLayerNode,SemioImageSnapshot,snapshot::RasterSnapshot};
use semio_s_artifact_raster_raster_editor::{RasterCommand,commands::flatten_layers::FlattenLayers};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use protocol::{ColdMutation,Mutation};
#[path="🎟️testkit/🦀️.rs"]mod funded;
fn fixture()->serde_json::Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn retire(document:RasterSnapshot){semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);}
#[test]
fn bake_workers_quote_their_actual_admitted_box_extent(){
    use semio_s_artifact_raster_raster_editor::{RasterPlayApp,commands::flatten_layers::LayerBakeWork};
    use semio_plugin::retained_command::ArtifactCommandWork;
    type App=semio_plugin::EditorApp<RasterPlayApp>;
    let flatten=LayerBakeWork::<false>::default();let merge=LayerBakeWork::<true>::default();
    assert_eq!(<LayerBakeWork<false> as ArtifactCommandWork<App>>::terminal_frame_release_bytes(&flatten),Some(std::mem::size_of::<LayerBakeWork<false>>()));
    assert_eq!(<LayerBakeWork<true> as ArtifactCommandWork<App>>::terminal_frame_release_bytes(&merge),Some(std::mem::size_of::<LayerBakeWork<true>>()));
}
#[test]
fn flatten_preserves_the_composite_and_restores_every_original_layer(){
    let fixture=fixture();
    for capacity in fixture["assetCapacities"].as_array().unwrap(){
        let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        document.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        document.canvas=semio_framework_pack_json::from_json_str(&fixture["canvas"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for(key,value)in fixture["images"].as_object().unwrap(){let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(value["width"].as_u64().unwrap() as u32,value["height"].as_u64().unwrap() as u32,serde_json::from_value(value["pixels"].clone()).unwrap());document.assets.insert(key.clone(),semio_s_artifact_raster_raster_model::mint_raster_image_child(key,&image)).unwrap();}
        let image=document.assets.get("blue").unwrap().local_owner::<SemioImageSnapshot>().unwrap();
        for index in document.assets.len()..capacity.as_u64().unwrap() as usize{let key=format!("spare-{index}");document.assets.insert(key.clone(),semio_s_artifact_raster_raster_model::mint_raster_image_child(&key,&image)).unwrap();}
        let before=document.clone();let command=RasterCommand::FlattenLayers(FlattenLayers{name:Some("Flattened Image".into())});let emit=funded::bake::<false>(&command,&document,None).unwrap().unwrap();let mut caller=OriginalWorkFixture::new();let mut inverses=Vec::new();
        for mutation in &emit.artifact_mutations{inverses.push(mutation.inverse(&document).unwrap());let(next,messages)=semio_os_kernel::apply_mutation(&document,mutation).unwrap();assert!(messages.is_empty());retire(std::mem::replace(&mut document,next));assert!(document.assets.len()<=64);}
        assert_eq!(document.layers.len(),1);assert_eq!(document.assets.len(),before.assets.len()-fixture["images"].as_object().unwrap().len()+1);
        for(key,asset)in &before.assets{if key.starts_with("spare-"){assert_eq!(document.assets.get(key),Some(asset));}}
        let RasterLayerNode::Pixel{image_key:Some(key),transform,name,..}=&document.layers[0]else{panic!("flattened pixels")};assert_eq!(name,"Flattened Image");assert_eq!((transform.x,transform.y),(-3.0,4.5));assert!(key.starts_with("image-"));
        let image=document.assets.get(key).unwrap().local_owner::<SemioImageSnapshot>().unwrap();assert_eq!(serde_json::to_value(&image.frames[0].rgba8).unwrap(),fixture["expected"]["pixels"]);
        for inverse in inverses.into_iter().rev().flatten(){let(next,messages)=semio_os_kernel::apply_mutation(&document,&inverse).unwrap();assert!(messages.is_empty());retire(std::mem::replace(&mut document,next));caller.retire_owned(inverse,funded::loan());}
        assert_eq!(document,before);caller.retire_owned(emit,funded::loan());caller.finish();retire(document);retire(before);
    }
}
#[test]
fn flatten_names_its_result_in_the_dispatching_locale_and_refuses_without_one(){
    let fixture=fixture();
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let nameless=RasterCommand::FlattenLayers(FlattenLayers{name:None});
    assert!(funded::bake::<false>(&nameless,&document,None).is_err(),"a nameless flatten without a locale names nothing");
    for (locale,expected) in [(semio_ui_locale::Locale::En,"Flattened Image"),(semio_ui_locale::Locale::De,"Reduziertes Bild")]{
        let view=semio_plugin::ViewModel::new(locale,semio_ui_locale::Terminology::Native);
        assert_eq!(semio_plugin::resolve_labels::<semio_s_artifact_raster_raster_editor::commands::flatten_layers::RasterFlattenLabels>(&view).flattened_image.as_str(),expected);
    }
    retire(document);
}
#[test]
fn flatten_preparation_is_cancellable_and_validates_the_name(){
    let fixture=fixture();let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for name in ["".to_owned(),"   ".into(),"x".repeat(121)]{let command=RasterCommand::FlattenLayers(FlattenLayers{name:Some(name)});assert!(funded::bake::<false>(&command,&document,None).is_err());}
    let before=document.clone();let command=RasterCommand::FlattenLayers(FlattenLayers{name:Some("Image".into())});for cut in [0,1,2,8]{assert!(funded::bake::<false>(&command,&document,Some(cut)).unwrap().is_none());assert_eq!(document,before);}retire(document);retire(before);
}
#[test]
fn flatten_refuses_a_protected_descendant_without_changing_the_document(){
    let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🔒️protection/🔣️.json")).unwrap();let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();let before=document.clone();let command=RasterCommand::FlattenLayers(FlattenLayers{name:Some("Flattened".into())});let error=funded::bake::<false>(&command,&document,None).err().expect("protected layers must refuse flatten");assert!(error.contains("locked"));assert_eq!(document,before);retire(document);retire(before);
}
#[test]
fn merge_down_cancellation_settles_within_the_fixture_close_budget(){
    let law=&fixture()["cancelSettlement"];let side=law["side"].as_u64().unwrap() as u32;let limit=law["maximumCloseTurns"].as_u64().unwrap() as usize;
    for advance in law["advanceTurns"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()){
        let mut caller=OriginalWorkFixture::new();let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
        let identity=r#"{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0}"#;
        let layers=["lower","upper"].map(|id|format!(r#"{{"kind":"pixel","id":"{id}","name":"{id}","visible":true,"opacity":1.0,"blendMode":"normal","transform":{identity},"mask":null,"width":{side},"height":{side},"imageKey":"{id}","locked":false}}"#)).join(",");
        document.layers=semio_framework_pack_json::from_json_str(&format!("[{layers}]"),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for(index,key)in ["lower","upper"].into_iter().enumerate(){let pixels:Vec<u8>=(0..side*side*4).map(|byte|(byte as usize*7+index*61) as u8).collect();let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(side,side,pixels);document.assets.insert(key.into(),semio_s_artifact_raster_raster_model::mint_raster_image_child(key,&image)).unwrap();}
        let before=document.clone();let command=RasterCommand::MergeDown(semio_s_artifact_raster_raster_editor::commands::merge_down::MergeDown{layer_id:"upper".into()});
        let mut owner=semio_s_artifact_raster_raster_editor::commands::flatten_layers::LayerBakeOwner::<true>::new(&command,&document,"").unwrap();
        for _ in 0..advance{if owner.output_ready(){break}caller.turn(funded::loan(),|cx|{let grant=cx.retained_grant();let (turn,_)=cx.with_original_source_effect(grant,|_,effect|owner.advance(&command,&document,32768,effect))?.expect("original bake effect funded");semio_framework_job::receive_original_retained_work(cx,turn)?;Ok(())}).unwrap();}
        owner.cancel();let close=semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy().close;let mut turns=0usize;
        while !owner.terminal_is_empty(){caller.turn(close,|cx|{let demand=owner.close_demands(32768)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.close_step(32768,effect))?;Ok(())}).unwrap();turns+=1;assert!(turns<=100_000);}
        eprintln!("CANCEL advance={advance} close_turns={turns}");
        assert!(turns<=limit,"cancelling after {advance} turns needed {turns} close turns");
        assert_eq!(document,before);caller.finish();retire(document);retire(before);
    }
}
