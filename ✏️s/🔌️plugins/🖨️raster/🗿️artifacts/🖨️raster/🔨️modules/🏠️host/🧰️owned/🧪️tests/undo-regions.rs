//! 🧪️ A repaint's undo entry holds only the old pixels of the rectangle it changed, and undo and redo restore exact bytes.
use semio_s_artifact_raster_raster_host::{RasterOneItemApply,RasterPreparedMutation};
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{RasterLayerMask,RasterLayerNode,RasterTransform,retire_raster_value_cold};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::{paint_stroke,write_pixel_region};
use semio_framework_job::OperationId;
use semio_framework_value::{RetainedAllocationEffect,retained_clone::RetainedCloneGrant};

fn with_effect<T>(grant:RetainedCloneGrant,budget:u64,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->T)->T{
    let mut turn=semio_framework_job::OriginalRetirementPump::new().turn(budget.max(1),u64::MAX,semio_framework_job::default_now_us,grant).unwrap();
    let(result,_)=turn.with_effect(|effect|run(&mut effect.nested_within(grant,budget))).unwrap().expect("test work quote");
    result
}

fn turn(apply:&mut RasterOneItemApply,source:&RasterSnapshot,mutation:&RasterMutation)->Option<RasterPreparedMutation>{
    let demand=apply.advance_demands(source,mutation,32768).unwrap();
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let turn=with_effect(grant,1<<16,|effect|apply.advance_controlled(source,mutation,OperationId(761),semio_framework_job::Generation(1),effect,||false));
    let(post,receipt)=turn.result.unwrap();
    assert!(receipt.fits(grant));
    post
}

fn commit(source:&RasterSnapshot,mutation:&RasterMutation)->(RasterSnapshot,Vec<RasterMutation>){
    let mut apply=RasterOneItemApply::new();
    for _ in 0..50_000_000{
        if let Some(RasterPreparedMutation{snapshot,inverse})=turn(&mut apply,source,mutation){return(snapshot,inverse.expect("a committed mutation carries its inverse"));}
    }
    panic!("mutation preparation failed to complete");
}

fn replay(source:&RasterSnapshot,rows:&[RasterMutation])->RasterSnapshot{
    let mut current:Option<RasterSnapshot>=None;
    for row in rows{
        let(snapshot,inverse)=commit(current.as_ref().unwrap_or(source),row);
        retire_raster_value_cold(inverse);
        if let Some(previous)=current.replace(snapshot){retire_raster_value_cold(previous);}
    }
    current.expect("an undo entry has at least one row")
}

fn held(rows:&[RasterMutation])->usize{
    rows.iter().map(|row|match row{
        RasterMutation::WritePixelRegion(value)=>value.samples.len(),
        RasterMutation::AddLayerAsset(value)=>value.asset.frames.iter().map(|frame|frame.rgba8.len()).sum(),
        _=>0,
    }).sum()
}

fn keyed(snapshot:&mut RasterSnapshot,side:u32,pixels:Vec<u8>)->String{
    let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(side,side,pixels);
    let key=semio_s_artifact_raster_raster_model::raster_image_content_id("image",&image);
    snapshot.assets.insert(key.clone(),semio_s_artifact_raster_raster_model::mint_raster_image_child(&key,&image)).unwrap();
    key
}

fn canvas(side:u32,pixel:[u8;4])->RasterSnapshot{
    let mut source=empty_raster_document();
    let key=keyed(&mut source,side,pixel.repeat(side as usize*side as usize));
    source.layers.push(RasterLayerNode::Pixel{id:"paint".into(),name:"Paint".into(),visible:true,locked:false,opacity:1.0,blend_mode:Default::default(),transform:RasterTransform::default(),mask:None,width:Some(side),height:Some(side),image_key:Some(key)});
    source
}

fn layer_key(snapshot:&RasterSnapshot,mask:bool)->String{
    let RasterLayerNode::Pixel{image_key,mask:layer_mask,..}=&snapshot.layers[0] else{unreachable!()};
    if mask{layer_mask.as_ref().unwrap().image_key.clone().unwrap()}else{image_key.clone().unwrap()}
}

fn bytes(snapshot:&RasterSnapshot,mask:bool)->Vec<u8>{
    snapshot.assets.get(&layer_key(snapshot,mask)).unwrap().local_owner::<semio_s_artifact_raster_raster_model::SemioImageSnapshot>().unwrap().frames[0].rgba8.clone()
}

struct Random(u32);
impl Random{fn next(&mut self,bound:u32)->u32{self.0=self.0.wrapping_mul(1664525).wrapping_add(1013904223);(self.0>>8)%bound}}

fn stroke(random:&mut Random,side:u32,target:&str,tool:&str,size:f64,spread:u32)->RasterMutation{
    let(x,y)=(f64::from(random.next(side)),f64::from(random.next(side)));
    let points=(0..1+random.next(6)).map(|_|paint_stroke::RasterStrokePoint{x:x+f64::from(random.next(spread)),y:y+f64::from(random.next(spread))}).collect();
    let color=vec![f64::from(random.next(256))/255.0,f64::from(random.next(256))/255.0,f64::from(random.next(256))/255.0,1.0];
    paint_stroke::paint_stroke("paint",target,tool,paint_stroke::RasterBrush{size,hardness:0.5,opacity:0.8,color},points)
}

/// 🔁️ Commits `edits`, walks history back and forward again and checks every version byte for byte.
fn round_trip(base:RasterSnapshot,edits:Vec<RasterMutation>,mask:bool){
    let mut versions=vec![base];
    let mut undo=Vec::new();
    for edit in &edits{
        let(snapshot,inverse)=commit(versions.last().unwrap(),edit);
        versions.push(snapshot);
        undo.push(inverse);
    }
    let mut current=replay(&versions[0],&edits);
    assert!(current==*versions.last().unwrap(),"a second replica converges on the same bytes and identity");
    for index in (0..edits.len()).rev(){
        if !undo[index].is_empty(){let restored=replay(&current,&undo[index]);retire_raster_value_cold(std::mem::replace(&mut current,restored));}
        assert!(current==versions[index],"undo of edit {index}");
        assert_eq!(bytes(&current,mask),bytes(&versions[index],mask),"undo bytes of edit {index}");
    }
    for index in 0..edits.len(){
        let(redone,inverse)=commit(&current,&edits[index]);
        retire_raster_value_cold(inverse);
        retire_raster_value_cold(std::mem::replace(&mut current,redone));
        assert!(current==versions[index+1],"redo of edit {index}");
        assert_eq!(layer_key(&current,mask),layer_key(&versions[index+1],mask));
    }
    retire_raster_value_cold(current);
    for version in versions{retire_raster_value_cold(version);}
    for rows in undo{retire_raster_value_cold(rows);}
    for edit in edits{retire_raster_value_cold(edit);}
}

#[test]
fn neutral_fixture_holds_exactly_the_changed_rectangle(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/undo-regions.json")).unwrap();
    let number=|value:&serde_json::Value|value.as_u64().unwrap() as u32;
    let side=number(&fixture["side"]);
    let background:[u8;4]=std::array::from_fn(|channel|number(&fixture["background"][channel]) as u8);
    let mut current=canvas(side,background);
    assert_eq!(layer_key(&current,false),fixture["initialKey"].as_str().unwrap());
    for edit in fixture["edits"].as_array().unwrap(){
        let samples=decode(edit["samples"].as_str().unwrap());
        let mutation=RasterMutation::WritePixelRegion(write_pixel_region::WritePixelRegion{layer_id:"paint".into(),target:"pixels".into(),x:number(&edit["x"]),y:number(&edit["y"]),width:number(&edit["width"]),height:number(&edit["height"]),samples});
        let(post,inverse)=commit(&current,&mutation);
        assert_eq!(layer_key(&post,false),edit["key"].as_str().unwrap());
        assert_eq!(inverse.len(),1);
        let RasterMutation::WritePixelRegion(restore)=&inverse[0] else{panic!("undo holds a whole image")};
        assert_eq!([restore.x,restore.y,restore.width,restore.height],std::array::from_fn(|index|number(&edit["changed"][index])));
        assert_eq!(held(&inverse),(restore.width*restore.height*4) as usize);
        let restored=replay(&post,&inverse);
        assert!(restored==current);
        retire_raster_value_cold(restored);retire_raster_value_cold(inverse);retire_raster_value_cold(mutation);
        retire_raster_value_cold(std::mem::replace(&mut current,post));
    }
    retire_raster_value_cold(current);
}

fn decode(text:&str)->Vec<u8>{
    let mut bytes=Vec::new();let(mut buffer,mut bits)=(0u32,0);
    for character in text.bytes().take_while(|character|*character!=b'='){
        let value=match character{b'A'..=b'Z'=>character-b'A',b'a'..=b'z'=>character-b'a'+26,b'0'..=b'9'=>character-b'0'+52,b'+'=>62,_=>63};
        buffer=(buffer<<6)|u32::from(value);bits+=6;
        if bits>=8{bits-=8;bytes.push((buffer>>bits) as u8);}
    }
    bytes
}

#[test]
fn random_brush_and_eraser_history_round_trips_exactly(){
    let mut random=Random(0x5eed);
    let edits=(0..24).map(|index|stroke(&mut random,160,"pixels",if index%5==4{"eraser"}else{"brush"},12.0,40)).collect();
    round_trip(canvas(160,[10,20,30,255]),edits,false);
}

#[test]
fn an_unnormalized_mask_is_restored_byte_for_byte(){
    let side=48;
    let mut base=canvas(side,[0,0,0,255]);
    let raw=(0..side*side).flat_map(|index|[(index%251) as u8,200,30,128]).collect();
    let key=keyed(&mut base,side,raw);
    let RasterLayerNode::Pixel{mask,..}=&mut base.layers[0] else{unreachable!()};
    *mask=Some(RasterLayerMask{enabled:true,linked:true,invert:false,width:Some(side),height:Some(side),image_key:Some(key),transform:RasterTransform::default()});
    let mut random=Random(7);
    let edits=(0..6).map(|_|stroke(&mut random,side,"mask","brush",6.0,8)).collect();
    round_trip(base,edits,true);
}

#[test]
fn an_image_not_filed_under_its_content_keeps_its_own_identity(){
    let mut base=empty_raster_document();
    let image=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(16,16,vec![0;16*16*4]);
    base.assets.insert("imported".into(),semio_s_artifact_raster_raster_model::mint_raster_image_child("imported",&image)).unwrap();
    base.layers.push(RasterLayerNode::Pixel{id:"paint".into(),name:"Paint".into(),visible:true,locked:false,opacity:1.0,blend_mode:Default::default(),transform:RasterTransform::default(),mask:None,width:Some(16),height:Some(16),image_key:Some("imported".into())});
    let mut random=Random(11);
    let edits=(0..3).map(|_|stroke(&mut random,8,"pixels","brush",4.0,4)).collect();
    round_trip(base,edits,false);
}

#[test]
fn cancelling_while_the_undo_rectangle_is_built_releases_every_owner(){
    let base=canvas(64,[0,0,0,255]);
    let mutation=stroke(&mut Random(3),32,"pixels","brush",16.0,16);
    let mut turns=0;
    loop{
        let mut apply=RasterOneItemApply::new();
        let mut finished=None;
        for _ in 0..turns{finished=turn(&mut apply,&base,&mutation);if finished.is_some(){break;}}
        if let Some(post)=finished{retire_raster_value_cold(post);break;}
        for _ in 0..1_000_000{
            if apply.terminal_is_empty(){break;}
            let demand=apply.close_demands(32768).unwrap();
            let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(32768),maximum_capacity_bytes:demand.capacity_bytes.max(1<<24),maximum_release_bytes:demand.release_bytes.max(1<<24),maximum_depth:64};
            with_effect(grant,256,|effect|apply.close_step(effect)).result.unwrap();
        }
        assert!(apply.terminal_is_empty(),"cancel after {turns} turns");
        turns+=7;
    }
    retire_raster_value_cold(base);retire_raster_value_cold(mutation);
}

#[test]
fn a_hundred_small_strokes_on_a_large_layer_hold_only_their_dabs(){
    let side=1024;
    let mut current=canvas(side,[0,0,0,255]);
    let mut random=Random(100);
    let mut total=0;
    for _ in 0..100{
        let mutation=stroke(&mut random,side-32,"pixels","brush",12.0,8);
        let(post,inverse)=commit(&current,&mutation);
        total+=held(&inverse);
        retire_raster_value_cold(inverse);retire_raster_value_cold(mutation);
        retire_raster_value_cold(std::mem::replace(&mut current,post));
    }
    assert!(total<=100*22*22*4,"100 dabs hold {total} bytes of old pixels");
    retire_raster_value_cold(current);
}

/// ⏱️ `--ignored --nocapture`, optimized: commit and undo of small dabs on a 4000×4000 layer and the old pixel bytes history holds.
#[test]
#[ignore]
fn dab_commit_and_undo_timing_on_4000_squared(){
    let side=4000;
    let mut current=canvas(side,[0,0,0,255]);
    let mut random=Random(4000);
    let(mut commits,mut undos,mut total)=(std::time::Duration::ZERO,std::time::Duration::ZERO,0);
    let count=10;
    for _ in 0..count{
        let mutation=stroke(&mut random,side-64,"pixels","brush",24.0,16);
        let started=std::time::Instant::now();
        let(post,inverse)=commit(&current,&mutation);
        commits+=started.elapsed();
        total+=held(&inverse);
        let started=std::time::Instant::now();
        let restored=replay(&post,&inverse);
        undos+=started.elapsed();
        retire_raster_value_cold(restored);retire_raster_value_cold(inverse);retire_raster_value_cold(mutation);
        retire_raster_value_cold(std::mem::replace(&mut current,post));
    }
    eprintln!("TIMING dabs={count} commit_mean_ms={:.1} undo_mean_ms={:.1} undo_held_bytes={total}",commits.as_secs_f64()*1000.0/f64::from(count),undos.as_secs_f64()*1000.0/f64::from(count));
    retire_raster_value_cold(current);
}
