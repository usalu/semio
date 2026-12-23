//! 🧪️ Incremental tile composites of a shared edit sequence equal full composites and a per-pixel reference.
use super::*;
use serde_json::Value;
use semio_framework_value::{RetainedCloneGrant,work::RetainedWorkLedger};
use std::{collections::BTreeMap,time::Instant};

const STOCK:RetainedCloneGrant=RetainedCloneGrant {maximum_items:1<<22,maximum_copy_bytes:1<<28,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:256};

#[derive(Clone)]
struct Node {id:String,opacity:f64,blend:CompositeBlend,visible:bool,transform:CompositeAffine,mask:Option<CompositeMask>,content:Content}
#[derive(Clone)]
enum Content {Pixels(String),Group(Vec<Node>),Adjustment(f64,f64)}
#[derive(Clone)]
struct Scene {width:u32,height:u32,origin:[f64;2],images:BTreeMap<String,Arc<RasterImage>>,layers:Vec<Node>}

fn fixture()->Value{serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()}
fn number(value:&Value)->u32{value.as_u64().unwrap() as u32}
fn affine(value:&Value)->CompositeAffine{std::array::from_fn(|i|value[i].as_f64().unwrap())}
fn bytes(value:&Value)->Vec<u8>{value.as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect()}
fn generated(spec:&Value)->RasterImage{
    let(width,height)=(number(&spec["width"]),number(&spec["height"]));let(base,step)=(bytes(&spec["base"]),bytes(&spec["step"]));
    let pixels=(0..height).flat_map(|y|(0..width).flat_map(move|x|(0..4).map(move|c|(x/8+y/8,c)))).map(|(k,c)|((u32::from(base[c])+u32::from(step[c])*k)%256) as u8).collect();
    RasterImage{width,height,pixels}
}
fn node(value:&Value)->Node{
    let mask=(!value["mask"].is_null()).then(||{
        let m=&value["mask"];let(width,height)=(number(&m["width"]),number(&m["height"]));
        let(base,step)=(number(&m["base"]),number(&m["step"]));
        let coverage:Vec<u8>=(0..height).flat_map(|y|(0..width).map(move|x|((base+step*(x/8+y/8))%256) as u8)).collect();
        CompositeMask{width,height,coverage:coverage.into(),transform:affine(&m["transform"]),invert:m["invert"].as_bool().unwrap()}
    });
    let content=match value["kind"].as_str().unwrap(){
        "pixels"=>Content::Pixels(value["image"].as_str().unwrap().into()),
        "group"=>Content::Group(value["children"].as_array().unwrap().iter().map(node).collect()),
        "adjustment"=>Content::Adjustment(value["brightness"].as_f64().unwrap(),value["contrast"].as_f64().unwrap()),
        kind=>panic!("unknown layer kind {kind}"),
    };
    Node{id:value["id"].as_str().unwrap().into(),opacity:value["opacity"].as_f64().unwrap(),blend:value["blend"].as_str().unwrap().parse().unwrap(),visible:value["visible"].as_bool().unwrap(),transform:affine(&value["transform"]),mask,content}
}
fn scene(value:&Value)->Scene{
    Scene{width:number(&value["canvas"]["width"]),height:number(&value["canvas"]["height"]),origin:[value["canvas"]["origin"][0].as_f64().unwrap(),value["canvas"]["origin"][1].as_f64().unwrap()],
        images:value["images"].as_object().unwrap().iter().map(|(key,spec)|(key.clone(),Arc::new(generated(spec)))).collect(),
        layers:value["layers"].as_array().unwrap().iter().map(node).collect()}
}
fn layer(node:&Node)->CompositeLayer{
    let content=match &node.content{Content::Pixels(key)=>CompositeContent::Pixels(key.clone()),Content::Group(children)=>CompositeContent::Group(children.iter().map(layer).collect()),Content::Adjustment(brightness,contrast)=>CompositeContent::Adjustment{brightness:*brightness,contrast:*contrast}};
    CompositeLayer{clipping:false,opacity:node.opacity,blend:node.blend,visible:node.visible,transform:node.transform,mask:node.mask.clone(),content}
}
fn job(scene:&Scene)->CompositeJob{
    CompositeJob::new(CompositeInput{width:scene.width,height:scene.height,origin:scene.origin,images:scene.images.iter().map(|(key,image)|(key.clone(),RasterSourceLease::Contiguous(RasterLease(Arc::clone(image))))).collect(),layers:scene.layers.iter().map(layer).collect()})
}
fn turn(job:&mut CompositeJob,grant:usize)->bool{job.advance(grant,&mut RetainedWorkLedger::new(STOCK),&mut None).unwrap().done}
fn full(scene:&Scene,grant:usize)->Vec<u8>{let mut job=job(scene);while !turn(&mut job,grant){}job.result().unwrap().pixels.clone()}

fn find<'a>(layers:&'a mut Vec<Node>,id:&str)->Option<&'a mut Node>{
    for node in layers{
        if node.id==id{return Some(node);}
        if let Content::Group(children)=&mut node.content{if let Some(found)=find(children,id){return Some(found);}}
    }
    None
}
fn edit(scene:&mut Scene,change:&Value){
    if let Some(set)=change.get("set"){
        let node=find(&mut scene.layers,set["id"].as_str().unwrap()).unwrap();
        if let Some(v)=set["opacity"].as_f64(){node.opacity=v;}
        if let Some(v)=set["blend"].as_str(){node.blend=v.parse().unwrap();}
        if let Some(v)=set["visible"].as_bool(){node.visible=v;}
        if let (Some(v),Content::Adjustment(brightness,_))=(set["brightness"].as_f64(),&mut node.content){*brightness=v;}
        if let Some(v)=set["invert"].as_bool(){node.mask.as_mut().unwrap().invert=v;}
        if set.get("transform").is_some(){node.transform=affine(&set["transform"]);}
    }
    if let Some(paint)=change.get("paint"){
        let key=paint["image"].as_str().unwrap();let mut image=(*scene.images[key]).clone();let rgba=bytes(&paint["rgba"]);
        let[x,y,w,h]:[u32;4]=std::array::from_fn(|i|number(&paint["rect"][i]));
        for row in y..y+h{for column in x..x+w{let at=(row*image.width+column) as usize*4;image.pixels[at..at+4].copy_from_slice(&rgba);}}
        scene.images.insert(key.into(),Arc::new(image));
    }
    if let Some(paint)=change.get("paintMask"){
        let mask=find(&mut scene.layers,paint["id"].as_str().unwrap()).unwrap().mask.as_mut().unwrap();
        let mut coverage=mask.coverage.to_vec();let[x,y,w,h]:[u32;4]=std::array::from_fn(|i|number(&paint["rect"][i]));
        for row in y..y+h{for column in x..x+w{coverage[(row*mask.width+column) as usize]=number(&paint["coverage"]) as u8;}}
        mask.coverage=coverage.into();
    }
    if let Some(order)=change.get("move"){
        let at=scene.layers.iter().position(|n|n.id==order["id"].as_str().unwrap()).unwrap();let moved=scene.layers.remove(at);
        let above=scene.layers.iter().position(|n|n.id==order["above"].as_str().unwrap()).unwrap();scene.layers.insert(above+1,moved);
    }
    if let Some(id)=change["remove"].as_str(){scene.layers.retain(|n|n.id!=id);}
    if let Some(added)=change.get("add"){scene.layers.push(node(added));}
    if let Some(canvas)=change.get("canvas"){
        scene.width=number(&canvas["width"]);scene.height=number(&canvas["height"]);scene.origin=[canvas["origin"][0].as_f64().unwrap(),canvas["origin"][1].as_f64().unwrap()];
    }
}

/// 🖼️ The shown picture as a host keeps it: finished tiles land on it, its plan and unfinished tiles seed the next composite.
struct Shown {pixels:Vec<u8>,plan:Option<CompositePlan>,stale:Vec<u32>,canvas:Vec<u8>,changed:Option<(usize,[u32;4])>}
impl Shown {
    /// 🔁️ Composites `scene` over the shown picture, abandoning after `stop` finished tiles.
    fn composite(&mut self,scene:&Scene,grant:usize,stop:usize,view:Option<[f64;4]>)->usize{
        let mut job=job(scene);
        job.refresh(CompositeRefresh{plan:self.plan.clone(),stale:self.stale.clone(),view,canvas:std::mem::take(&mut self.canvas),changed:self.changed});
        let mut done=false;
        while !done&&!(job.tiling()&&job.finished_tiles()>=stop){done=turn(&mut job,grant);}
        let(width,height)=(scene.width as usize,scene.height as usize);
        let carried=self.plan.as_ref().and_then(|plan|plan.carry(scene.origin).map(|offset|(plan.width(),plan.height(),offset)));
        if self.plan.as_ref().is_none_or(|plan|plan.width()!=scene.width||plan.height()!=scene.height||plan.origin()!=scene.origin){
            let mut pixels=vec![0;width*height*4];
            if let Some((old_width,old_height,[dx,dy]))=carried{
                for y in 0..old_height as i64{for x in 0..old_width as i64{
                    let(tx,ty)=(x+dx,y+dy);
                    if tx>=0&&ty>=0&&(tx as usize)<width&&(ty as usize)<height{let to=(ty as usize*width+tx as usize)*4;let from=(y*i64::from(old_width)+x) as usize*4;pixels[to..to+4].copy_from_slice(&self.pixels[from..from+4]);}
                }}
            }
            self.pixels=pixels;
        }
        let(finished,total)=(job.finished_tiles(),job.tiles());
        let source=if done{&job.result().unwrap().pixels[..]}else{job.canvas()};
        for at in 0..finished{
            let[left,top,right,bottom]=tile_rect(job.tile(at),scene.width,scene.height);
            for y in top..bottom{let row=(y as usize*width+left as usize)*4..(y as usize*width+right as usize)*4;self.pixels[row.clone()].copy_from_slice(&source[row]);}
        }
        self.stale=(finished..total).map(|at|job.tile(at)).collect();self.plan=Some(job.plan());self.canvas=job.take_canvas();
        total
    }
}
fn shown()->Shown{Shown{pixels:Vec::new(),plan:None,stale:Vec::new(),canvas:Vec::new(),changed:None}}

/// 🐢️ The compositor's definition evaluated one pixel over the whole stack at a time, without tiles or culling.
fn pixel(scene:&Scene,layers:&[Node],world:CompositeAffine,x:f64,y:f64,mut back:[f64;4])->[f64;4]{
    for node in layers{
        if !node.visible||node.opacity<=0.0{continue;}
        let own=multiply(world,node.transform);
        let mask=node.mask.as_ref().map(|m|Mask{width:m.width,height:m.height,coverage:m.coverage.clone(),invert:m.invert,inverse:inverse(multiply(own,m.transform)).unwrap()});
        let amount=node.opacity*coverage(&mask,x,y);
        match &node.content{
            Content::Pixels(key)=>{
                let image=&scene.images[key];
                if let Some(at)=index_at(&inverse(own).unwrap(),x,y,image.width,image.height){
                    let data=&image.pixels[at*4..at*4+4];
                    back=source_over(back,std::array::from_fn(|c|f64::from(data[c])/255.0),f64::from(data[3])/255.0*amount,node.blend);
                }
            }
            Content::Group(children)=>{
                let above=pixel(scene,children,own,x,y,[0.0;4]);
                back=source_over(back,[above[0],above[1],above[2]],above[3]*amount,node.blend);
            }
            Content::Adjustment(brightness,contrast)=>if back[3]>0.0{
                let slope=2.0_f64.powf(contrast*4.0);let intercept=(brightness-0.5)*slope+0.5;let below=[back[0],back[1],back[2]];
                let mixed=blend(below,below.map(|c|(c*slope+intercept).clamp(0.0,1.0)),node.blend);
                for c in 0..3 {back[c]=below[c]*(1.0-amount)+mixed[c]*amount;}
            },
        }
    }
    back
}
fn reference(scene:&Scene)->Vec<u8>{
    let mut out=Vec::with_capacity(scene.width as usize*scene.height as usize*4);
    for row in 0..scene.height{for column in 0..scene.width{
        let color=pixel(scene,&scene.layers,IDENTITY,scene.origin[0]+f64::from(column)+0.5,scene.origin[1]+f64::from(row)+0.5,[0.0;4]);
        out.extend(color.map(|c|(c.clamp(0.0,1.0)*255.0).round() as u8));
    }}
    out
}
fn differences(actual:&[u8],expected:&[u8])->usize{assert_eq!(actual.len(),expected.len());actual.iter().zip(expected).filter(|(a,b)|a!=b).count()}

#[test]
fn incremental_tiles_equal_full_composites_after_every_edit(){
    let fixture=fixture();let mut current=scene(&fixture);let mut previous=current.clone();let mut picture=shown();
    assert_eq!(picture.composite(&current,1<<20,usize::MAX,None),9);
    assert_eq!(differences(&picture.pixels,&reference(&current)),0,"first composite");
    for(index,change) in fixture["edits"].as_array().unwrap().iter().enumerate(){
        let name=change["name"].as_str().unwrap();
        if change["undo"].as_bool()==Some(true){current=previous.clone();}else{previous=current.clone();edit(&mut current,change);}
        let grant=[1<<20,97,4096][index%3];
        let tiles=picture.composite(&current,grant,usize::MAX,Some([0.0,0.0,64.0,64.0]));
        assert_eq!(tiles,change["tiles"].as_u64().unwrap() as usize,"{name}: tiles");
        assert_eq!(differences(&picture.pixels,&full(&current,1<<20)),0,"{name}: full");
        assert_eq!(differences(&picture.pixels,&reference(&current)),0,"{name}: reference");
    }
}
#[test]
fn a_changed_rectangle_composites_what_comparing_the_whole_image_does(){
    let fixture=fixture();let mut current=scene(&fixture);let mut picture=shown();
    picture.composite(&current,1<<20,usize::MAX,None);
    for change in fixture["edits"].as_array().unwrap(){
        let Some(paint)=change.get("paint") else{continue};
        edit(&mut current,change);
        let[x,y,w,h]:[u32;4]=std::array::from_fn(|i|number(&paint["rect"][i]));
        picture.changed=Some((Arc::as_ptr(&current.images[paint["image"].as_str().unwrap()]) as usize,[x,y,x+w,y+h]));
        picture.composite(&current,97,usize::MAX,None);
        assert_eq!(differences(&picture.pixels,&full(&current,1<<20)),0);
    }
}
#[test]
fn an_abandoned_composite_keeps_its_finished_tiles_and_the_next_one_completes_the_rest(){
    let fixture=fixture();let mut current=scene(&fixture);let mut previous=current.clone();let mut picture=shown();
    picture.composite(&current,4096,2,None);
    assert_eq!(picture.stale.len(),7);
    for change in fixture["edits"].as_array().unwrap(){
        if change["undo"].as_bool()==Some(true){current=previous.clone();}else{previous=current.clone();edit(&mut current,change);}
        picture.composite(&current,97,1,None);
    }
    picture.composite(&current,1<<20,usize::MAX,None);
    assert!(picture.stale.is_empty());
    assert_eq!(differences(&picture.pixels,&full(&current,1<<20)),0);
}
#[test]
fn tiles_in_view_come_first_and_progress_counts_only_covered_pixels(){
    let current=scene(&fixture());let mut job=job(&current);
    job.refresh(CompositeRefresh{view:Some([520.0,480.0,600.0,520.0]),..Default::default()});
    while !job.tiling(){turn(&mut job,1);}
    assert_eq!(job.tile(0),8);
    let(mut previous,mut total)=(0,0);
    while !turn(&mut job,1000){let p=job.progress();assert!(p.completed>=previous&&p.completed-previous<=1000&&p.completed<=p.total);previous=p.completed;total=p.total;}
    let p=job.progress();assert_eq!(p.completed,p.total);assert_eq!(p.total,total);
    assert!(p.total<600*520*14);
}
#[test]
fn source_over_cases_match_the_shared_expectation(){
    let data=&fixture()["sourceOver"];
    let mut current=Scene{width:number(&data["width"]),height:number(&data["height"]),origin:[0.0;2],images:BTreeMap::new(),layers:Vec::new()};
    for(index,value) in data["layers"].as_array().unwrap().iter().enumerate(){
        let key=index.to_string();
        current.images.insert(key.clone(),Arc::new(RasterImage{width:number(&value["width"]),height:number(&value["height"]),pixels:bytes(&value["pixels"])}));
        current.layers.push(Node{id:key.clone(),opacity:1.0,blend:CompositeBlend::Normal,visible:true,transform:[1.0,0.0,0.0,1.0,value["at"][0].as_f64().unwrap(),value["at"][1].as_f64().unwrap()],mask:None,content:Content::Pixels(key)});
    }
    assert_eq!(full(&current,7),bytes(&data["expected"]));
}

/// 🐌️ The traversal before tiling for flat layers: one pixel of one command per step over the whole canvas, without its ledger.
fn per_pixel_steps(job:&CompositeJob)->Vec<u8>{
    let(width,count)=(job.width,job.count);let mut out=vec![0;count*4];let mut buffer=[[0.0_f64;4];TILE];
    for start in (0..count).step_by(TILE){
        for step in &job.commands{
            for offset in 0..TILE.min(count-start){
                let p=start+offset;let x=job.origin[0]+(p%width) as f64+0.5;let y=job.origin[1]+(p/width) as f64+0.5;
                match std::hint::black_box(&step.command) {
                    Command::Draw{image,inverse,style}=>if let Some(at)=index_at(inverse,x,y,image.width(),image.height()){
                        let data=image.rgba(at).unwrap();let amount=style.opacity*coverage(&style.mask,x,y);
                        buffer[offset]=source_over(buffer[offset],std::array::from_fn(|c|f64::from(data[c])/255.0),f64::from(data[3])/255.0*amount,style.blend);
                    },
                    Command::Commit=>{for c in 0..4 {out[p*4+c]=(buffer[offset][c].clamp(0.0,1.0)*255.0).round() as u8;}buffer[offset]=[0.0;4];}
                    _=>unreachable!("flat layers only"),
                }
            }
        }
    }
    out
}

/// ⏱️ Run in release: `repo cargo test --release -p semio-framework-pixels composite_bench -- --ignored --nocapture`.
#[test]
#[ignore="timing run"]
fn composite_bench(){
    const EDGE:u32=4000;const LAYERS:usize=20;
    let image=|seed:u8|Arc::new(RasterImage{width:EDGE,height:EDGE,pixels:(0..EDGE as usize*EDGE as usize*4).map(|i|if i%4==3{128}else{(i as u8).wrapping_mul(7).wrapping_add(seed)}).collect()});
    let images=BTreeMap::from([("a".to_owned(),image(1)),("b".to_owned(),image(101))]);
    let layers=(0..LAYERS).map(|at|Node{id:at.to_string(),opacity:0.9,blend:CompositeBlend::Normal,visible:true,transform:IDENTITY,mask:None,content:Content::Pixels(if at%2==0{"a"}else{"b"}.into())}).collect();
    let mut current=Scene{width:EDGE,height:EDGE,origin:[0.0;2],images,layers};
    let work=f64::from(EDGE)*f64::from(EDGE)*LAYERS as f64;
    let mut compiled=job(&current);while !compiled.tiling(){turn(&mut compiled,1<<20);}
    let started=Instant::now();let expected=per_pixel_steps(&compiled);let before=started.elapsed().as_secs_f64();drop(compiled);
    println!("before (per-pixel steps over the whole canvas, no ledger): {:.0} ms, {:.1} M layer pixels/s; one dab cost the same full pass",before*1e3,work/before/1e6);
    let mut picture=shown();
    let started=Instant::now();picture.composite(&current,1<<20,usize::MAX,None);let after=started.elapsed().as_secs_f64();
    println!("after, full composite: {:.0} ms, {:.1} M layer pixels/s",after*1e3,work/after/1e6);
    assert_eq!(differences(&picture.pixels,&expected),0);
    let mut painted=(*current.images["a"]).clone();
    for y in 2000..2064_usize{for x in 2000..2064_usize{let at=(y*EDGE as usize+x)*4;painted.pixels[at..at+4].copy_from_slice(&[255,0,0,255]);}}
    current.images.insert("dab".into(),Arc::new(painted));
    find(&mut current.layers,"10").unwrap().content=Content::Pixels("dab".into());
    let started=Instant::now();let tiles=picture.composite(&current,1<<20,usize::MAX,None);let dab=started.elapsed().as_secs_f64();
    println!("after, one 64x64 brush dab: {:.1} ms, {tiles} tiles, including planning, change detection and copying finished tiles",dab*1e3);
    assert_eq!(differences(&picture.pixels,&full(&current,1<<20)),0);
}
