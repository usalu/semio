//! 🧪️ Shared raster-stack vectors independently checked against librsvg in TypeScript.
use super::*;
use serde_json::Value;
use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
const STOCK:RetainedCloneGrant=RetainedCloneGrant {maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<25,maximum_release_bytes:1<<26,maximum_depth:256};
fn step(job:&mut RasterStackJob,grant:usize)->Result<PixelProgress,PixelEditError>{job.advance(grant,&mut RetainedWorkLedger::new(STOCK),&mut None)}
fn drive(job:&mut RasterStackJob,grant:usize)->PixelProgress{loop{let p=step(job,grant).unwrap();if p.done{return p;}assert!(job.last_turn_work()>0,"funded stack turn made no progress");}}
fn fixture()->Value {serde_json::from_str(crate::text("🧩️compositing/🗂️layers/🧪️tests/🧫️fixtures/🔣️.json")).unwrap()}
fn transform(value:&Value)->RasterStackTransform {RasterStackTransform {x:value["x"].as_f64().unwrap(),y:value["y"].as_f64().unwrap(),a:value["a"].as_f64().unwrap(),b:value["b"].as_f64().unwrap(),c:value["c"].as_f64().unwrap(),d:value["d"].as_f64().unwrap()}}
fn layer(value:&Value)->RasterStackLayer {
    let extent=|v:&Value|v.as_u64().map(|n|n as u32);
    let mask=(!value["mask"].is_null()).then(||{let m=&value["mask"];RasterStackMask {enabled:m["enabled"].as_bool().unwrap(),linked:m["linked"].as_bool().unwrap(),invert:m["invert"].as_bool().unwrap(),transform:transform(&m["transform"]),width:extent(&m["width"]),height:extent(&m["height"]),image_key:m["imageKey"].as_str().map(str::to_owned)}});
    let content=match value["kind"].as_str().unwrap(){
        "pixel"=>RasterStackContent::Pixel {width:extent(&value["width"]),height:extent(&value["height"]),image_key:value["imageKey"].as_str().map(str::to_owned)},
        "group"=>RasterStackContent::Group(value["children"].as_array().unwrap().iter().map(layer).collect()),
        "adjustment"=>RasterStackContent::BrightnessContrast {brightness:value["params"]["brightness"].as_f64().unwrap_or(0.0),contrast:value["params"]["contrast"].as_f64().unwrap_or(0.0)},
        "effect"=>RasterStackContent::Effect(crate::compositing::tests::effect(&value["effect"])),
        _=>panic!("Unknown fixture layer"),
    };
    RasterStackLayer {clipping:value["clipping"].as_bool().unwrap_or(false),id:value["id"].as_str().unwrap().into(),visible:value["visible"].as_bool().unwrap(),opacity:value["opacity"].as_f64().unwrap(),blend_mode:value["blendMode"].as_str().unwrap().parse().unwrap(),transform:transform(&value["transform"]),mask,content}
}
fn input(case:&Value)->RasterStackInput {
    let data=fixture();
    RasterStackInput {layers:case["layers"].as_array().unwrap().iter().map(layer).collect(),images:data["images"].as_object().unwrap().iter().map(|(key,v)|(key.clone(),semio_framework_pixels::retirement::RasterSourceLease::Contiguous(RasterLease(Arc::new(RasterImage {width:v["width"].as_u64().unwrap() as u32,height:v["height"].as_u64().unwrap() as u32,pixels:v["pixels"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect()}))))).collect()}
}
#[test]
fn raster_stack_matches_shared_svg_mask_vectors(){
    for case in fixture()["cases"].as_array().unwrap(){for grant in [1,17,256]{
        let mut job=RasterStackJob::new(input(case));
        let mut previous=0;
        loop {let p=step(&mut job,grant).unwrap();assert!(p.completed>=previous&&p.completed-previous<=grant);assert!(p.total>=p.completed);previous=p.completed;if p.done{break;}}
        let result=job.into_result(&mut crate::BlockingTurns::new(65536)).unwrap();assert!(!result.empty);assert_eq!([result.image.width,result.image.height],[3,1]);
        assert_eq!(result.origin,[case["origin"][0].as_f64().unwrap(),case["origin"][1].as_f64().unwrap()]);
        assert_eq!(result.image.pixels.chunks_exact(4).map(|p|p[3]).collect::<Vec<_>>(),case["alpha"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect::<Vec<_>>());
    }}
}
#[test]
fn raster_stack_cancels_before_publishing_and_bounds_grants(){
    let source=&fixture()["cases"][0];
    assert!(RasterStackJob::new(input(source)).into_result(&mut crate::BlockingTurns::new(65536)).is_err());
    let mut job=RasterStackJob::new(input(source));
    assert!(step(&mut job,0).is_err());assert!(step(&mut job,1048577).is_err());assert!(!step(&mut job,1).unwrap().done);
    job.cancel();assert_eq!(step(&mut job,1),Err(PixelEditError::Cancelled));assert!(job.into_result(&mut crate::BlockingTurns::new(65536)).is_err());
}
#[test]
fn raster_stack_shares_mask_leases_and_preserves_transparent_bounds(){
    let mut shared=input(&fixture()["cases"][0]);let mut second=shared.layers[0].clone();second.id="second".into();shared.layers.push(second);
    let mut job=RasterStackJob::new(shared);drive(&mut job,1);let result=job.into_result(&mut crate::BlockingTurns::new(65536)).unwrap();assert!(!result.empty);assert_eq!([result.image.width,result.image.height],[3,1]);
    let mut source=input(&fixture()["cases"][0]);let mut blank=source.layers.pop().unwrap();blank.mask=None;
    if let RasterStackContent::Pixel {image_key,..}=&mut blank.content{*image_key=None;}
    let transform=RasterStackTransform {x:0.0,y:0.0,a:1.0,b:0.0,c:0.0,d:1.0};
    for depth in 0..32 {blank=RasterStackLayer {clipping:false,id:format!("group-{depth}"),visible:true,opacity:if depth==0{0.0}else{1.0},blend_mode:CompositeBlend::Normal,transform,mask:None,content:RasterStackContent::Group(vec![blank])};}
    let mut job=RasterStackJob::new(RasterStackInput {layers:vec![blank],images:vec![]});
    let p=drive(&mut job,1);assert_eq!(p.completed,p.total);
    let result=job.into_result(&mut crate::BlockingTurns::new(65536)).unwrap();assert!(!result.empty);assert_eq!([result.image.width,result.image.height],[3,1]);assert_eq!(result.image.pixels,vec![0;12]);
    let mut empty=RasterStackJob::new(RasterStackInput {layers:vec![],images:vec![]});assert!(!step(&mut empty,1).unwrap().done);drive(&mut empty,1);
    let result=empty.into_result(&mut crate::BlockingTurns::new(65536)).unwrap();assert!(result.empty);assert_eq!(result.image.pixels,vec![0;4]);
}
#[test]
fn raster_stack_moves_published_output_through_retirement_without_copy(){
    for row in fixture()["cases"].as_array().unwrap(){for grant in [1,7,4096]{
        let mut job=RasterStackJob::new(input(row));drive(&mut job,grant);
        let pointer=job.result().unwrap().image.pixels.as_ptr();let output=job.into_result(&mut crate::BlockingTurns::new(65536)).unwrap();assert_eq!(output.image.pixels.as_ptr(),pointer);
        assert_eq!(output.image.pixels.chunks_exact(4).map(|p|p[3]).collect::<Vec<_>>(),row["alpha"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect::<Vec<_>>());
    }}
}
fn solid_stack(data:&Value)->RasterStackInput{
    let number=|row:&Value,key:&str|row[key].as_u64().unwrap() as u32;
    let(width,height)=(f64::from(number(data,"width")),f64::from(number(data,"height")));
    let rows=data["layers"].as_array().unwrap();
    let layers=rows.iter().map(|row|{
        let key=row["key"].as_str().unwrap().to_owned();
        let transform=RasterStackTransform {x:f64::from(number(row,"left"))+f64::from(number(row,"width"))/2.0-width/2.0,y:f64::from(number(row,"top"))+f64::from(number(row,"height"))/2.0-height/2.0,a:1.0,b:0.0,c:0.0,d:1.0};
        RasterStackLayer {clipping:false,id:key.clone(),visible:true,opacity:1.0,blend_mode:CompositeBlend::Normal,transform,mask:None,content:RasterStackContent::Pixel {width:None,height:None,image_key:Some(key)}}
    }).collect();
    let images=rows.iter().map(|row|{
        let color:Vec<u8>=row["rgba"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect();
        let(width,height)=(number(row,"width"),number(row,"height"));
        (row["key"].as_str().unwrap().to_owned(),semio_framework_pixels::retirement::RasterSourceLease::Contiguous(RasterLease(Arc::new(RasterImage {width,height,pixels:color.repeat((width*height) as usize)}))))
    }).collect();
    RasterStackInput {layers,images}
}
#[test]
fn raster_stack_bands_equal_the_whole_canvas_bytes(){
    let data:Value=serde_json::from_str(crate::text("🧩️compositing/🗂️layers/🧪️tests/🧫️fixtures/🎞️bands.json")).unwrap();
    let(width,height)=(data["width"].as_u64().unwrap() as u32,data["height"].as_u64().unwrap() as u32);
    let mut whole=RasterStackJob::new(solid_stack(&data));drive(&mut whole,4096);
    let whole=whole.into_result(&mut crate::BlockingTurns::new(65536)).unwrap();assert_eq!([whole.image.width,whole.image.height],[width,height]);
    for probe in data["probes"].as_array().unwrap(){let at=(probe["y"].as_u64().unwrap() as usize*width as usize+probe["x"].as_u64().unwrap() as usize)*4;assert_eq!(whole.image.pixels[at..at+4].iter().map(|&v|u64::from(v)).collect::<Vec<_>>(),probe["rgba"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()).collect::<Vec<_>>());}
    for grant in [97,4096,65536]{
        let mut job=RasterStackJob::new(solid_stack(&data));job.banded();
        let mut joined=Vec::new();let mut bands=0;
        loop{
            if let Some((columns,rows,first,pixels))=job.band(){
                assert_eq!((columns,rows,first as usize*width as usize*4),(width,height,joined.len()));assert!(pixels.len()<=width as usize*256*4);
                joined.extend_from_slice(pixels);bands+=1;
                if job.progress().done{break;}
                job.next_band();
            }
            step(&mut job,grant).unwrap();
        }
        assert_eq!(bands,height.div_ceil(256));assert_eq!(joined,whole.image.pixels);
    }
}

#[test]
fn raster_stack_canvas_cases_crop_pad_and_clip(){
    let law:Value=serde_json::from_str(crate::text("🧩️compositing/🗂️layers/🧪️tests/🧫️fixtures/🖼️canvas.json")).unwrap();
    let bytes=|value:&Value|value.as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect::<Vec<_>>();
    for case in law["cases"].as_array().unwrap(){
        let images=law["images"].as_object().unwrap().iter().map(|(key,v)|(key.clone(),semio_framework_pixels::retirement::RasterSourceLease::Contiguous(RasterLease(Arc::new(RasterImage {width:v["width"].as_u64().unwrap() as u32,height:v["height"].as_u64().unwrap() as u32,pixels:bytes(&v["pixels"])}))))).collect();
        let mut job=RasterStackJob::new(RasterStackInput {layers:case["layers"].as_array().unwrap().iter().map(layer).collect(),images});
        let size=[case["canvas"]["width"].as_u64().unwrap() as u32,case["canvas"]["height"].as_u64().unwrap() as u32];
        job.frame([case["canvas"]["x"].as_f64().unwrap(),case["canvas"]["y"].as_f64().unwrap()],size);
        drive(&mut job,4096);
        let result=job.into_result(&mut crate::BlockingTurns::new(65536)).unwrap();
        assert_eq!(([result.image.width,result.image.height],result.empty),(size,case["empty"].as_bool().unwrap()),"{}",case["name"]);
        assert_eq!(result.origin,[case["origin"][0].as_f64().unwrap(),case["origin"][1].as_f64().unwrap()],"{}",case["name"]);
        assert_eq!(result.image.pixels,bytes(&case["expected"]),"{}",case["name"]);
    }
}
#[test]
fn raster_stack_effect_layers_give_the_bytes_of_the_compositor_cases(){
    let law:Value=serde_json::from_str(crate::text("🧩️compositing/🧪️tests/🎛️effect-content/🔣️.json")).unwrap();
    let transform=RasterStackTransform {x:0.0,y:0.0,a:1.0,b:0.0,c:0.0,d:1.0};
    let plain=|id:&str,opacity,content|RasterStackLayer {clipping:false,id:id.into(),visible:true,opacity,blend_mode:CompositeBlend::Normal,transform,mask:None,content};
    for row in law["cases"].as_array().unwrap(){
        let image=&law["images"][row["image"].as_str().unwrap()];
        let(width,height)=(image["width"].as_u64().unwrap() as u32,image["height"].as_u64().unwrap() as u32);
        let bytes=|value:&Value|value.as_array().unwrap().iter().map(|n|n.as_u64().unwrap() as u8).collect::<Vec<_>>();
        let source=semio_framework_pixels::retirement::RasterSourceLease::Contiguous(semio_framework_pixels::retirement::RasterLease(std::sync::Arc::new(crate::RasterImage {width,height,pixels:bytes(&image["pixels"])})));
        let layers=vec![plain("base",1.0,RasterStackContent::Pixel {width:None,height:None,image_key:Some("base".into())}),plain("effect",row["opacity"].as_f64().unwrap(),RasterStackContent::Effect(crate::compositing::tests::effect(&row["effect"])))];
        let mut job=RasterStackJob::new(RasterStackInput {layers,images:vec![("base".into(),source)]});
        drive(&mut job,4096);
        assert_eq!(job.into_result(&mut crate::BlockingTurns::new(65536)).unwrap().image.pixels,bytes(&row["expected"]),"{}",row["name"]);
    }
}
