//! 🧪️ Merge fidelity: the composite view before and after a real retained merge, over random pixels, opacities and masks.
#[allow(dead_code)]
#[path="../../🥞️flatten-layers/🧪️tests/🎟️testkit/🦀️.rs"]mod funded;
use protocol::{ColdMutation, Mutation};
use semio_s_artifact_raster_raster_editor::{RasterCommand,commands::merge_layers::MergeLayers};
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
    let emit=funded::drive(semio_s_artifact_raster_raster_editor_merge::admit(&command,document,&ids).map(|(owner,_)|owner),&command,document,None).unwrap().unwrap();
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

/// 📐️ LAW: merging two layers leaves every pixel of the exported picture where it was: every parity of both layers and of the
/// canvas, centred, offset and negative places, turned and scaled layers, masks and opacity. Merging is not exact, and not
/// asserted here, when a layer outside the merged set shows through a blend mode or an adjustment above it.
#[test]
fn merging_moves_no_pixel_at_every_parity_offset_turn_scale_mask_and_opacity(){
    let mut state=0x9e37_79b9_u32;
    let places:[(f64,f64);3]=[(0.0,0.0),(3.0,-5.0),(-7.5,2.5)];
    let turns:[[f64;4];4]=[[1.0,0.0,0.0,1.0],[0.0,1.0,-1.0,0.0],[2.0,0.0,0.0,2.0],[0.8,0.6,-0.6,0.8]];
    for canvas in [(16_u32,16_u32),(17,15)]{
        for (below_width,below_height) in [(8_u64,8_u64),(9,7),(9,8),(8,7)]{
            for (above_width,above_height) in [(4_u64,4_u64),(5,3),(5,4),(4,3)]{
                for (case,&(dx,dy)) in places.iter().enumerate(){
                    for (turn,matrix) in turns.iter().enumerate(){
                        let row=|id:&str,width:u64,height:u64,x:f64,y:f64,opacity:f64,mask:bool|json!({"id":id,"width":width,"height":height,"left":x-width as f64/2.0,"top":y-height as f64/2.0,"opacity":opacity,"mask":mask});
                        let rows=[row("below",below_width,below_height,0.0,0.0,1.0,case==1),row("above",above_width,above_height,dx,dy,if turn%2==0{1.0}else{0.5},case==2)];
                        let mut before=document(&rows,"random","random",&mut state);
                        before.canvas=semio_s_artifact_raster_raster_model::RasterCanvas::centered(canvas.0,canvas.1);
                        if let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel{transform,..}=&mut before.layers[1]{
                            [transform.a,transform.b,transform.c,transform.d]=*matrix;
                        }
                        let after=merged(&before,&json!(["below","above"]));
                        let (shown,kept)=(view(&before),view(&after));
                        assert_eq!((shown.0,shown.1),(kept.0,kept.1));
                        let worst=shown.2.iter().zip(&kept.2).map(|(left,right)|left.abs_diff(*right)).max().unwrap_or(0);
                        assert!(worst<=1,"canvas {canvas:?} below {below_width}x{below_height} above {above_width}x{above_height} at {dx},{dy} turn {turn}: {worst}");
                        retire(before);retire(after);
                    }
                }
            }
        }
    }
}

/// 🧭️ LAW: merging layers inside a moved, magnified or turned group, nested or not, leaves the exported picture as it was; the
/// group's placement is applied once. Shrinking groups have their own law below.
#[test]
fn merging_inside_a_moved_magnified_or_turned_group_moves_no_pixel(){
    let mut state=0x1234_5678_u32;
    let placements:[[f64;6];6]=[[1.0,0.0,0.0,1.0,5.0,-3.0],[1.0,0.0,0.0,1.0,2.5,-1.5],[2.0,0.0,0.0,2.0,1.0,1.0],[0.0,1.0,-1.0,0.0,0.0,0.0],[0.0,1.0,-1.0,0.0,3.5,2.0],[0.8,0.6,-0.6,0.8,1.5,-2.0]];
    for (below,above) in [((8_u64,8_u64),(4_u64,4_u64)),((9,7),(5,3)),((8,7),(5,4))]{
        for [a,b,c,d,x,y] in placements{
            for nested in [false,true]{
                let row=|id:&str,size:(u64,u64)|json!({"id":id,"width":size.0,"height":size.1,"left":-(size.0 as f64)/2.0,"top":-(size.1 as f64)/2.0,"opacity":1.0,"mask":false});
                let mut before=document(&[row("below",below),row("above",above)],"random","random",&mut state);
                let group=|id:&str,transform:Value|->semio_s_artifact_raster_raster_model::RasterLayerNode{
                    semio_framework_pack_json::from_json_str(&json!({"kind":"group","id":id,"name":id,"visible":true,"opacity":1.0,"blendMode":"normal","transform":transform,"mask":null,"locked":false,"children":[]}).to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
                };
                let mut inner=group("inner",json!({"x":x,"y":y,"a":a,"b":b,"c":c,"d":d}));
                if let semio_s_artifact_raster_raster_model::RasterLayerNode::Group{children,..}=&mut inner{ children.extend(before.layers.drain(..)); }
                if nested{
                    let mut outer=group("outer",json!({"x":1.0,"y":2.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0}));
                    if let semio_s_artifact_raster_raster_model::RasterLayerNode::Group{children,..}=&mut outer{ children.push(inner); }
                    before.layers.push(outer);
                }else{
                    before.layers.push(inner);
                }
                let after=merged(&before,&json!(["below","above"]));
                let (shown,kept)=(view(&before),view(&after));
                let worst=shown.2.iter().zip(&kept.2).map(|(left,right)|left.abs_diff(*right)).max().unwrap_or(0);
                assert!(worst<=1,"{below:?}+{above:?} under {a},{b},{c},{d},{x},{y} nested {nested}: {worst}");
                retire(before);retire(after);
            }
        }
    }
}

/// 🧭️ LAW: merging inside a shrinking group keeps the pixels at full size. Layers on one pixel grid leave the picture as it
/// was. A layer half a pixel off that grid shows at most its neighbouring pixel: half a layer pixel, less than half a
/// document pixel.
#[test]
fn merging_inside_a_shrinking_group_keeps_full_size_within_half_a_layer_pixel(){
    let mut state=1_u32;
    for scale in [0.5_f64,0.75,0.3]{
        for (below,above,place,one_grid) in [((9_u32,7_u32),(5_u32,3_u32),(0.0,0.0),true),((8,8),(4,4),(0.0,0.0),true),((9,8),(5,4),(0.0,0.0),true),((9,7),(5,3),(1.0,-1.0),true),((9,7),(4,4),(1.0,-1.0),false),((8,7),(5,4),(1.0,-1.0),false)]{
            let mut before=document(&[],"random","random",&mut state);
            let mut children=Vec::new();
            for (id,(width,height),(x,y),tag) in [("below",below,(0.0,0.0),10_u8),("above",above,place,200)]{
                asset(&mut before,id,width,height,(0..height).flat_map(|row|(0..width).flat_map(move|column|[column as u8,row as u8,tag,255])).collect());
                children.push(semio_framework_pack_json::from_json_str::<semio_s_artifact_raster_raster_model::RasterLayerNode>(&json!({"kind":"pixel","id":id,"name":id,"visible":true,"opacity":1.0,"blendMode":"normal","transform":{"x":x,"y":y,"a":1.0,"b":0.0,"c":0.0,"d":1.0},"mask":null,"locked":false,"width":width,"height":height,"imageKey":id}).to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
            }
            let mut group=semio_framework_pack_json::from_json_str::<semio_s_artifact_raster_raster_model::RasterLayerNode>(&json!({"kind":"group","id":"group","name":"group","visible":true,"opacity":1.0,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":scale,"b":0.0,"c":0.0,"d":scale},"mask":null,"locked":false,"children":[]}).to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
            if let semio_s_artifact_raster_raster_model::RasterLayerNode::Group{children:held,..}=&mut group{ held.extend(children); }
            before.layers.push(group);
            let after=merged(&before,&json!(["below","above"]));
            let (shown,kept)=(view(&before),view(&after));
            for (left,right) in shown.2.chunks_exact(4).zip(kept.2.chunks_exact(4)){
                if one_grid{
                    assert_eq!(left,right,"{below:?}+{above:?} at {scale}");
                }else if left[3]>0&&right[3]>0&&left[2]==right[2]{
                    assert!(left[0].abs_diff(right[0])<=1&&left[1].abs_diff(right[1])<=1,"{below:?}+{above:?} at {scale}: {left:?} {right:?}");
                }
            }
            retire(before);retire(after);
        }
    }
}
