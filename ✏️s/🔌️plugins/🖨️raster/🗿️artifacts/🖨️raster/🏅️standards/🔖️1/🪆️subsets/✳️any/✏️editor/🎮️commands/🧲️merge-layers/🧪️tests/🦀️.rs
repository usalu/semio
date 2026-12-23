//! 🧪️ Merge fidelity: the composite view before and after a real retained merge, over random pixels, opacities and masks.
#[allow(dead_code)]
#[path="../../🥞️flatten-layers/🧪️tests/🎟️testkit/🦀️.rs"]mod funded;
use protocol::{ColdMutation, Mutation};
use semio_s_artifact_raster_raster_editor::{layer_selection::merge_range,RasterCommand,commands::merge_layers::MergeLayers};
use semio_s_artifact_raster_raster_io::raster_composite_image;
use semio_s_artifact_raster_raster_model::{mint_raster_image_child,semio_image_from_rgba8,snapshot::RasterSnapshot};
use serde_json::{json,Value};

fn next(state:&mut u32)->u8{*state^=*state<<13;*state^=*state>>17;*state^=*state<<5;(*state>>8) as u8}

fn asset(document:&mut RasterSnapshot,key:&str,width:u32,height:u32,pixels:Vec<u8>){
    let image=semio_image_from_rgba8(width,height,pixels);
    document.assets.insert(key.to_string(),mint_raster_image_child(key,&image)).unwrap();
}

fn document(rows:&[Value],alpha:&str,backdrop:&str,state:&mut u32)->RasterSnapshot{
    let identity=json!({"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0});
    let layers:Vec<Value>=rows.iter().map(|row|{
        let id=row["id"].as_str().unwrap();
        let (width,height)=(row["width"].as_u64().unwrap(),row["height"].as_u64().unwrap());
        let mut transform=identity.clone();
        transform["x"]=json!(row["left"].as_f64().unwrap()+width as f64/2.0);
        transform["y"]=json!(row["top"].as_f64().unwrap()+height as f64/2.0);
        let mask=if row["mask"]==json!(true){json!({"enabled":true,"linked":true,"invert":false,"width":width,"height":height,"imageKey":format!("{id}-mask"),"transform":identity.clone()})}else{Value::Null};
        json!({"kind":"pixel","id":id,"name":id,"visible":true,"opacity":row["opacity"],"blendMode":"normal","transform":transform,"mask":mask,"locked":false,"width":width,"height":height,"imageKey":id})
    }).collect();
    let text=json!({"schema":"s.raster.raster","id":"fidelity","title":"Fidelity","canvas":{"x":-256.0,"y":-256.0,"width":512,"height":512},"layers":layers}).to_string();
    let mut document:RasterSnapshot=semio_framework_pack_json::from_json_str(&text,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (index,row) in rows.iter().enumerate(){
        let id=row["id"].as_str().unwrap();
        let (width,height)=(row["width"].as_u64().unwrap() as u32,row["height"].as_u64().unwrap() as u32);
        let mut pixels:Vec<u8>=(0..width*height*4).map(|_|next(state)).collect();
        if alpha=="opaque"||(backdrop=="opaque"&&index==0){pixels.chunks_exact_mut(4).for_each(|pixel|pixel[3]=255);}
        asset(&mut document,id,width,height,pixels);
        if row["mask"]==json!(true){
            let coverage:Vec<u8>=(0..width*height).flat_map(|_|{let value=next(state);[value,value,value,255]}).collect();
            asset(&mut document,&format!("{id}-mask"),width,height,coverage);
        }
    }
    document
}

fn retire(document:RasterSnapshot){semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);}

fn view(document:&RasterSnapshot)->(u32,u32,Vec<u8>){
    let image=raster_composite_image(document).unwrap();
    (image.width,image.height,image.frames[0].rgba8.clone())
}

fn merged(document:&RasterSnapshot,selection:&Value)->RasterSnapshot{
    let ids:Vec<String>=selection.as_array().unwrap().iter().map(|id|id.as_str().unwrap().into()).collect();
    let command=RasterCommand::MergeLayers(MergeLayers{layer_ids:ids.clone()});
    let emit=funded::drive(semio_s_artifact_raster_raster_editor_merge::admit(&command,document,&ids),&command,document,None).unwrap().unwrap();
    let mut current=document.clone();
    let mut inverses=Vec::new();
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    for mutation in &emit.artifact_mutations{
        inverses.push(mutation.inverse(&current).unwrap());
        let (next,messages)=semio_os_kernel::apply_mutation(&current,mutation).unwrap();
        assert!(messages.is_empty(),"{messages:?}");
        retire(std::mem::replace(&mut current,next));
    }
    let mut restored=current.clone();
    for inverse in inverses.into_iter().rev().flat_map(|steps|steps.into_iter().rev()){
        let (next,messages)=semio_os_kernel::apply_mutation(&restored,&inverse).unwrap();
        assert!(messages.is_empty(),"{messages:?}");
        retire(std::mem::replace(&mut restored,next));
        caller.retire_owned(inverse,funded::loan());
    }
    assert_eq!(&restored,document,"one undo returns the merged layers");
    retire(restored);
    caller.retire_owned(emit,funded::loan());caller.finish();
    current
}

#[test]
fn a_merge_stays_within_its_stated_rounding_of_the_composite_view(){
    let fixture:Value=serde_json::from_str(include_str!("🧫️fixtures/🎲️fidelity.json")).unwrap();
    let mut state=fixture["seed"].as_u64().unwrap() as u32;
    for case in fixture["cases"].as_array().unwrap(){
        let before=document(case["layers"].as_array().unwrap(),case["alpha"].as_str().unwrap(),case["backdrop"].as_str().unwrap(),&mut state);
        let after=merged(&before,&case["selection"]);
        let (first,second)=(view(&before),view(&after));
        assert_eq!((first.0,first.1),(second.0,second.1),"{case}");
        let maximum=&case["maximum"];
        for (left,right) in first.2.chunks_exact(4).zip(second.2.chunks_exact(4)){
            assert!(left[3].abs_diff(right[3]) as u64<=maximum["alpha"].as_u64().unwrap(),"{} {left:?} {right:?}",case["name"]);
            for channel in 0..3{
                if let Some(bound)=maximum["straight"].as_u64(){assert!(left[channel].abs_diff(right[channel]) as u64<=bound,"{} {left:?} {right:?}",case["name"]);}
                if let Some(bound)=maximum["premultiplied"].as_f64(){
                    let shown=|pixel:&[u8]|f64::from(pixel[channel])*f64::from(pixel[3])/255.0;
                    assert!((shown(left)-shown(right)).abs()<=bound,"{} {left:?} {right:?}",case["name"]);
                }
            }
        }
        retire(after);
        retire(before);
    }
}

#[test]
fn a_merge_samples_on_the_pixel_grid_of_the_view(){
    let fixture:Value=serde_json::from_str(include_str!("🧫️fixtures/🎲️fidelity.json")).unwrap();
    let case=&fixture["alignment"];
    let mut state=fixture["seed"].as_u64().unwrap() as u32;
    let before=document(case["layers"].as_array().unwrap(),"opaque","opaque",&mut state);
    let after=merged(&before,&case["selection"]);
    assert_eq!(view(&before),view(&after),"{case}");
    retire(after);
    retire(before);
}

fn outline(text:&str)->Vec<Value>{
    fn parse(tokens:&mut std::iter::Peekable<std::str::Chars<'_>>)->Vec<Value>{
        let mut parsed=Vec::new();
        loop{
            while tokens.next_if_eq(&' ').is_some(){}
            if tokens.next_if_eq(&']').is_some()||tokens.peek().is_none(){return parsed;}
            let locked=tokens.next_if_eq(&'!').is_some();
            let hidden=tokens.next_if_eq(&'~').is_some();
            let mut id=String::new();
            while let Some(letter)=tokens.next_if(|letter|!" []".contains(*letter)){id.push(letter);}
            let group=tokens.next_if_eq(&'[').is_some();
            let mut layer=json!({"kind":if group{"group"}else{"pixel"},"id":id,"name":id,"visible":!hidden,"opacity":1,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0},"mask":null,"locked":locked});
            if group{layer["children"]=Value::Array(parse(tokens));}else{layer["width"]=json!(2);layer["height"]=json!(2);layer["imageKey"]=Value::Null;}
            parsed.push(layer);
        }
    }
    parse(&mut text.chars().peekable())
}

#[test]
fn admission_matches_the_shared_vectors(){
    let fixture:Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for (rows,admitted) in [(&fixture["admitted"],true),(&fixture["refused"],false)]{
        for row in rows.as_array().unwrap(){
            let text=json!({"schema":"s.raster.raster","id":"merge","title":"Merge","canvas":{"x":-256.0,"y":-256.0,"width":512,"height":512},"layers":outline(row["outline"].as_str().unwrap())}).to_string();
            let document:RasterSnapshot=semio_framework_pack_json::from_json_str(&text,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            let ids:Vec<String>=row["selection"].as_array().unwrap().iter().map(|id|id.as_str().unwrap().into()).collect();
            let found=merge_range(&document.layers,&ids);
            if admitted{
                let range=found.unwrap();
                assert_eq!(json!([range.parent_id,range.start,range.count]),json!([row["parent"],row["start"],row["count"]]),"{row}");
            }else{
                assert_eq!(found.err(),Some(row["code"].as_str().unwrap()),"{row}");
            }
        }
    }
}
