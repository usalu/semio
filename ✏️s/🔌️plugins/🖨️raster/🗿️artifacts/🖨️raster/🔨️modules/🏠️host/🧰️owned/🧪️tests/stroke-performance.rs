//! 🧪️ A long stroke previews and commits bounded to its region, pixel-identical to the whole-image rasterizer.
use semio_s_artifact_raster_raster_host::{RasterOneItemApply,RasterPreparedMutation,RasterPreviewSeed};
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{RasterLayerNode,RasterTransform,retire_raster_value_cold};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_framework_job::OperationId;
use semio_framework_value::{RetainedAllocationEffect,retained_clone::RetainedCloneGrant};

fn with_effect<T>(grant:RetainedCloneGrant,budget:u64,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->T{
    let mut turn=semio_framework_job::OriginalRetirementPump::new().turn(budget.max(1),u64::MAX,semio_framework_job::default_now_us,grant).unwrap();
    let(result,_)=turn.with_effect(|effect|run(&mut effect.nested_within(grant,budget))).unwrap().expect("test work quote");
    result
}
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke;
use semio_framework_pixels::{RasterImage,editing::{paint_stroke_in_place,PixelBrush,PixelEditJob,PixelOperation}};

fn canvas(side:u32)->RasterSnapshot{
    let mut source=empty_raster_document();
    let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(side,side,vec![0;side as usize*side as usize*4]);
    source.assets.insert("source".into(),semio_s_artifact_raster_raster_model::mint_raster_image_child("source",&image)).unwrap();
    source.layers.push(RasterLayerNode::Pixel{id:"paint".into(),name:"Paint".into(),visible:true,locked:false,clipping:false, alpha_locked: false,opacity:1.0,blend_mode:Default::default(),transform:RasterTransform::default(),mask:None,width:Some(side),height:Some(side),image_key:Some("source".into()), content: None, style: None});
    source
}

fn snake(count:usize,side:f64)->Vec<paint_stroke::RasterStrokePoint>{
    (0..count).map(|index|{let t=index as f64;paint_stroke::RasterStrokePoint::on_grid(20.0+t*(side-40.0)/count as f64,side/2.0+side*0.35*(t/60.0).sin())}).collect()
}

fn brush()->paint_stroke::RasterBrush{paint_stroke::RasterBrush{ pressure_size: false, pressure_opacity: false,size:24.0,hardness:0.5,opacity:0.8,color:vec![1.0,0.2,0.1,1.0]}}

fn stroke(points:&[paint_stroke::RasterStrokePoint])->RasterMutation{paint_stroke::paint_stroke("paint","pixels","brush",brush(),points.to_vec())}

fn leaf_of(mutation:&RasterMutation)->&paint_stroke::PaintStroke{match mutation{RasterMutation::PaintStroke(leaf)=>leaf,_=>unreachable!()}}

fn run(apply:&mut RasterOneItemApply,source:&RasterSnapshot,mutation:&RasterMutation)->RasterPreparedMutation{
    for _ in 0..10_000_000{let demand=apply.advance_demands(source,mutation,32768).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};let turn=with_effect(grant,1<<16,|effect|apply.advance_controlled(source,mutation,OperationId(754),semio_framework_job::Generation(1),effect,||false));let(post,receipt)=turn.result.unwrap();assert!(receipt.fits(grant));if let Some(post)=post{assert!(apply.terminal_is_empty());return post;}}
    panic!("stroke preparation failed to complete");
}

fn layer_pixels(snapshot:&RasterSnapshot)->Vec<u8>{
    let RasterLayerNode::Pixel{image_key:Some(key),..}=&snapshot.layers[0] else{unreachable!()};
    snapshot.assets.get(key).unwrap().local_owner::<semio_s_artifact_raster_raster_model::SemioImageSnapshot>().unwrap().frames[0].rgba8.clone()
}

fn oracle(side:u32,points:&[paint_stroke::RasterStrokePoint])->Vec<u8>{
    let b=brush();
    let operation=PixelOperation::Stroke(PixelBrush{pen:None,points:points.iter().map(|point|[point.x,point.y]).collect(),size:b.size,opacity:b.opacity,hardness:b.hardness,color:[255,51,26,255],erase:false});
    let mut job=PixelEditJob::new(RasterImage{width:side,height:side,pixels:vec![0;side as usize*side as usize*4]},operation,None).unwrap();
    while !job.advance(65536).unwrap().done{}
    job.result().unwrap().pixels.clone()
}

fn retire(snapshot:RasterPreparedMutation){retire_raster_value_cold(snapshot);}

#[test]
fn long_stroke_commit_is_pixel_identical_to_the_whole_image_rasterizer(){
    let side=256;let points=snake(2000,f64::from(side));let source=canvas(side);let mutation=stroke(&points);
    let post=run(&mut RasterOneItemApply::new(),&source,&mutation);
    assert_eq!(layer_pixels(&post.snapshot),oracle(side,&points));
    retire(post);retire_raster_value_cold(source);retire_raster_value_cold(mutation);
}

/// ✂️ What one tick paints: the sample before it and the samples it adds.
fn tick(points:&[paint_stroke::RasterStrokePoint],end:usize)->RasterMutation{stroke(&points[end.saturating_sub(17)..end])}

#[test]
fn incremental_preview_ticks_equal_the_whole_stroke_preview(){
    let side=256;let points=snake(640,f64::from(side));let source=canvas(side);
    let mut seed:Option<RasterPreviewSeed>=None;
    for end in (16..=points.len()).step_by(16){
        let mutation=tick(&points,end);
        let mut apply=RasterOneItemApply::for_preview_seeded(seed.take());
        let post=run(&mut apply,&source,&mutation);
        assert_eq!(layer_pixels(&post.snapshot),oracle(side,&points[..end]),"tick ending at {end}");
        seed=Some(RasterPreviewSeed::from_preview(&post.snapshot,leaf_of(&mutation)));
        retire(post);retire_raster_value_cold(mutation);
    }
    retire_raster_value_cold(source);
}

/// 🧵️ The unbroken stroke on a blank canvas, found without chunks: every segment painted on its own, each pixel keeping
/// its strongest alpha.
fn segments(side:u32,brush:&paint_stroke::RasterBrush,points:&[paint_stroke::RasterStrokePoint])->Vec<u8>{
    let mut image=vec![0_u8;side as usize*side as usize*4];
    for pair in points.windows(2){
        let operation=paint_stroke::operation_with_points(&paint_stroke::PaintStroke{layer_id:"paint".into(),target:"pixels".into(),tool:"brush".into(),brush:brush.clone(),points:Vec::new(),selection:None,split:None},pair.iter().map(|point|[point.x,point.y]).collect(),0);
        let mut one=RasterImage{width:side,height:side,pixels:vec![0;image.len()]};
        let Some(rect)=paint_stroke_in_place(&mut one,&operation,None).unwrap()else{continue};
        for y in rect.y..rect.y+rect.height{for x in rect.x..rect.x+rect.width{let at=(y as usize*side as usize+x as usize)*4;if one.pixels[at+3]>image[at+3]{image[at..at+4].copy_from_slice(&one.pixels[at..at+4]);}}}
    }
    image
}

/// 🐍️ The fixture's serpentine: `count` samples along rows of a `width`-pixel canvas.
fn serpentine(count:usize,width:usize)->Vec<paint_stroke::RasterStrokePoint>{
    let span=width-8;
    (0..count).map(|index|{let(row,at)=(index/span,index%span);paint_stroke::RasterStrokePoint{ pressure: 255,x:4.5+((if row%2==0{at}else{span-1-at}) as f64),y:4.5+((row*3%span) as f64)}}).collect()
}

#[test]
fn long_strokes_of_the_fixture_preview_and_commit_as_one_unbroken_stroke(){
    let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🧵️long-strokes/🔣️.json")).unwrap();
    let side=law["side"].as_u64().unwrap()as u32;let tick_points=law["tick"].as_u64().unwrap()as usize;
    for row in law["cases"].as_array().unwrap(){
        let name=row["name"].as_str().unwrap();
        let brush=paint_stroke::RasterBrush{ pressure_size: false, pressure_opacity: false,size:row["size"].as_f64().unwrap(),hardness:row["hardness"].as_f64().unwrap(),opacity:row["opacity"].as_f64().unwrap(),color:vec![1.0,0.0,0.0,1.0]};
        let points=serpentine(row["samples"].as_u64().unwrap()as usize,side as usize);
        assert_eq!(paint_stroke::stroke_chunks(points.len()).map(|chunk|chunk.len()).collect::<Vec<_>>(),row["chunks"].as_array().unwrap().iter().map(|count|count.as_u64().unwrap()as usize).collect::<Vec<_>>(),"{name}");
        let expected=segments(side,&brush,&points);
        let source=canvas(side);
        let make=|run:&[paint_stroke::RasterStrokePoint]|->RasterMutation{paint_stroke::paint_stroke("paint","pixels","brush",brush.clone(),run.to_vec())};
        let whole=make(&points);
        let post=run(&mut RasterOneItemApply::new(),&source,&whole);
        assert_eq!(layer_pixels(&post.snapshot),expected,"{name}: commit");
        retire(post);
        let mut seed:Option<RasterPreviewSeed>=None;let mut shown=Vec::new();let mut start=0;
        while start<points.len(){
            let end=points.len().min(start+tick_points);
            let mutation=make(&points[start.saturating_sub(1)..end]);
            let post=run(&mut RasterOneItemApply::for_preview_seeded(seed.take()),&source,&mutation);
            seed=Some(RasterPreviewSeed::from_preview(&post.snapshot,leaf_of(&mutation)));
            shown=layer_pixels(&post.snapshot);
            retire(post);retire_raster_value_cold(mutation);start=end;
        }
        assert_eq!(shown,expected,"{name}: preview");
        retire_raster_value_cold(whole);retire_raster_value_cold(source);
    }
}

#[test]
#[ignore]
fn stroke_timing_2000_points_on_2048_squared(){
    let side=2048;let points=snake(2000,f64::from(side));let source=canvas(side);
    let started=std::time::Instant::now();let mut ticks=0;
    let mut seed:Option<RasterPreviewSeed>=None;
    for end in (16..=points.len()).step_by(16){
        let mutation=tick(&points,end);
        let mut apply=RasterOneItemApply::for_preview_seeded(seed.take());
        let post=run(&mut apply,&source,&mutation);
        seed=Some(RasterPreviewSeed::from_preview(&post.snapshot,leaf_of(&mutation)));
        retire(post);retire_raster_value_cold(mutation);ticks+=1;
    }
    let preview=started.elapsed();
    let mutation=stroke(&points);let started=std::time::Instant::now();
    let post=run(&mut RasterOneItemApply::new(),&source,&mutation);
    let commit=started.elapsed();
    eprintln!("TIMING preview_ticks={ticks} preview_total_ms={} commit_ms={}",preview.as_millis(),commit.as_millis());
    retire(post);retire_raster_value_cold(mutation);retire_raster_value_cold(source);
    let mut total_ms=0.0;
    for count in [250usize,1000,2000]{
        let b=brush();let operation=PixelOperation::Stroke(PixelBrush{pen:None,points:points[..count].iter().map(|point|[point.x,point.y]).collect(),size:b.size,opacity:b.opacity,hardness:b.hardness,color:[255,51,26,255],erase:false});
        let started=std::time::Instant::now();
        let mut job=PixelEditJob::new(RasterImage{width:side,height:side,pixels:vec![0;side as usize*side as usize*4]},operation,None).unwrap();
        while !job.advance(65536).unwrap().done{}
        let painted=job.into_result().unwrap();
        let painted_ms=started.elapsed().as_secs_f64()*1000.0;
        let started=std::time::Instant::now();
        let blank=painted.pixels==vec![0u8;painted.pixels.len()];
        let compare_ms=started.elapsed().as_secs_f64()*1000.0;
        let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(side,side,painted.pixels);
        let started=std::time::Instant::now();
        let mut hash=semio_s_artifact_raster_raster_model::RasterImageContentHash::new();while !hash.advance(&image,32768).unwrap().done{}
        let hash_ms=started.elapsed().as_secs_f64()*1000.0;
        eprintln!("LEGACY-REFERENCE points={count} whole_image_paint_ms={painted_ms:.1} compare_ms={compare_ms:.1} sha256_ms={hash_ms:.1} blank={blank}");
        total_ms+=painted_ms+compare_ms+hash_ms;
    }
    eprintln!("LEGACY-REFERENCE mean_tick_ms={:.1} extrapolated_125_ticks_ms={:.0}",total_ms/3.0,total_ms/3.0*125.0);
}
