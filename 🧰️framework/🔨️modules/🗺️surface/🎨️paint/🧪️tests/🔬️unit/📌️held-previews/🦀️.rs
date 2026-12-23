//! 📌️ Held previews: the ledger and patch fixtures shared with the React host, and the raster host under lagging images,
//! refusals, undo, another person's pixels, two layers, blend modes and the eraser.
use super::super::gesture::held_previews::{patch::{Patch,PatchBlend,PatchPixels},published_presses,HeldPreviews,LayerPicture};
use super::super::gesture::resend::Resends;
use super::super::*;
use serde_json::{json,Value};

fn fixture()->Value{serde_json::from_str(include_str!("../../🧫️fixtures/📌️held-previews/🔣️.json")).unwrap()}

fn text(value:&Value)->String{value.as_str().unwrap().to_owned()}

fn bytes(value:&Value)->Vec<u8>{serde_json::from_value(value.clone()).unwrap()}

fn presses(document:Option<&Value>)->Option<super::super::gesture::held_previews::Presses>{published_presses(&document.map_or_else(||json!({}),|presses|json!({"presses":presses})).to_string())}

#[test]
fn the_ledger_ends_the_previews_the_shared_fixtures_name(){
    for case in fixture()["ledger"].as_array().unwrap(){
        let mut held=HeldPreviews::<()>::default();
        for step in case["steps"].as_array().unwrap(){
            if let Some(add)=step.get("add"){
                let target=if add["target"]=="mask"{PaintTarget::Mask}else{PaintTarget::Pixels};
                held.add(&text(&add["press"]),&text(&add["layer"]),target,Some(text(&add["seen"])),());
                continue;
            }
            let publication=&step["publication"];
            held.publish(presses(publication.get("presses")));
            let ended=held.observe(|layer,target|{
                let found=publication["pictures"].get(format!("{layer}/{}",if target==PaintTarget::Mask{"mask"}else{"pixels"}))?;
                Some(LayerPicture{named:text(&found["named"]),shown:found["shown"].as_str().map(str::to_owned)})
            });
            assert_eq!(ended.iter().map(|held|held.press.clone()).collect::<Vec<_>>(),step["ends"].as_array().unwrap().iter().map(text).collect::<Vec<_>>(),"{}",case["name"]);
        }
    }
}

#[test]
fn patches_lay_the_views_of_the_shared_fixture(){
    let fixture=fixture();
    let composite=&fixture["composite"];
    let size:[u32;2]=serde_json::from_value(composite["size"].clone()).unwrap();
    let patch=|stroke:&Value|{
        let rect:[u32;4]=serde_json::from_value(stroke["rect"].clone()).unwrap();
        let area=((rect[2]-rect[0])*(rect[3]-rect[1])) as usize;
        let blend=if stroke["blend"]=="erase"{PatchBlend::Erase}else{PatchBlend::Over};
        Patch{extent:(size[0],size[1]),rect,pixels:PatchPixels::Cropped{pixels:bytes(&stroke["rgba"]).repeat(area),blend}}
    };
    let render=|skip:Option<&str>|{
        let mut image=bytes(&composite["base"]).repeat((size[0]*size[1]) as usize);
        for stroke in composite["strokes"].as_array().unwrap(){
            if stroke["press"].as_str()!=skip{assert!(patch(stroke).lay((size[0],size[1]),&mut image));}
        }
        image
    };
    assert_eq!(render(None),bytes(&composite["views"][0]["rgba"]));
    assert_eq!(render(composite["refused"]["press"].as_str()),bytes(&composite["refused"]["rgba"]));
}

/// 🧪️ A raster host over a `paper` and an `ink` layer whose guest is the test.
struct Guest{host:RasterHost,size:u32,names:std::collections::BTreeMap<String,String>,applied:Vec<(String,String)>,refused:Vec<(String,String)>,withdrawn:Vec<(String,String)>,failed:Vec<(String,String)>,session:String,blend:&'static str}

fn png(size:u32,pixels:&[u8])->Vec<u8>{semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage{width:size,height:size,pixels:pixels.to_vec()}).unwrap()}

impl Guest{
    fn new(blend:&'static str)->Self{
        let fixture=fixture();
        let size=fixture["host"]["size"].as_u64().unwrap() as u32;
        let screen=fixture["host"]["screen"].as_u64().unwrap() as u32;
        let mut host=RasterHost::new();
        host.set_size(screen,screen,1.0);
        host.set_brush_size(fixture["host"]["brush"]["size"].as_f64().unwrap() as f32);
        host.set_brush_opacity(fixture["host"]["brush"]["opacity"].as_f64().unwrap() as f32);
        let mut guest=Self{host,size,names:Default::default(),applied:Vec::new(),refused:Vec::new(),withdrawn:Vec::new(),failed:Vec::new(),session:"g1".into(),blend};
        guest.name("paper","paper-0");
        guest.name("ink","ink-0");
        guest.publish();
        let paper=bytes(&fixture["host"]["base"]).repeat((size*size) as usize);
        guest.deliver("paper","paper-0",&paper);
        guest.deliver("ink","ink-0",&vec![0;(size*size*4) as usize]);
        guest
    }

    fn publish(&mut self){
        let ledger=|layer:&str|{
            let of=|list:&[(String,String)]|list.iter().filter(|(held,_)|held==layer).map(|(_,press)|press.clone()).collect::<Vec<_>>();
            json!({"applied":of(&self.applied),"refused":of(&self.refused),"withdrawn":of(&self.withdrawn),"failed":of(&self.failed)})
        };
        let layer=|id:&str,blend:&str|json!({"kind":"pixel","id":id,"imageKey":id,"blendMode":blend,"width":self.size,"height":self.size,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}});
        let document=json!({"schema":"raster.document","session":self.session,"layers":[layer("paper",""),layer("ink",self.blend)],"presses":{"paper":ledger("paper"),"ink":ledger("ink")}});
        self.host.sync_document_json(&document.to_string()).unwrap();
    }

    fn name(&mut self,layer:&str,name:&str){
        self.names.insert(layer.to_owned(),name.to_owned());
        self.host.name_pictures(self.names.iter().map(|(key,name)|(key.as_str(),name.as_str())));
    }

    /// 📦️ Delivers the picture published as `content`, whatever the newest publication names by now.
    fn deliver(&mut self,layer:&str,content:&str,pixels:&[u8]){
        self.host.begin_upload_named_image_key(layer,content,&png(self.size,pixels)).unwrap();
        while self.host.uploads_pending(){self.host.advance_uploads(65536).unwrap();}
    }

    fn paint(&mut self,layer:&str,utility:&str,at:&Value)->String{
        self.host.sync_interaction(&[layer.to_owned()],None);
        self.host.set_active_utility(utility);
        let [x,y]:[f64;2]=serde_json::from_value(at.clone()).unwrap();
        self.host.pointer_down_screen(x,y,0);
        self.host.pointer_up_screen(x+4.0,y);
        self.host.take_paint_edit().expect("an edit").press
    }

    fn view(&self,layer:&str)->Vec<u8>{self.host.buffers.paint[layer].pixels.clone()}

    fn composite(&mut self)->Vec<u8>{
        for _ in 0..1024{if self.host.advance_composite(65536).unwrap().done{return self.host.composite_pixels().unwrap().pixels.to_vec();}}
        panic!("composite did not finish");
    }
}

#[test]
fn twenty_strokes_under_lagging_images_are_never_missing_or_drawn_twice(){
    let fixture=fixture();
    let lag=fixture["sequence"]["lag"].as_u64().unwrap() as usize;
    let mut guest=Guest::new("");
    let mut views=vec![guest.view("ink")];
    let mut presses=Vec::new();
    for (stroke,at) in fixture["host"]["strokes"].as_array().unwrap().iter().enumerate().map(|(index,at)|(index+1,at)){
        presses.push(guest.paint("ink","paintBrush",at));
        views.push(guest.view("ink"));
        assert_ne!(views[stroke],views[stroke-1],"stroke {stroke} shows at once");
        guest.applied.push(("ink".into(),presses[stroke-1].clone()));
        guest.name("ink",&format!("ink-{stroke}"));
        guest.publish();
        if stroke>lag{
            let image=views[stroke-lag].clone();
            guest.deliver("ink",&format!("ink-{}",stroke-lag),&image);
        }
        assert_eq!(guest.view("ink"),views[stroke],"stroke {stroke}");
        assert_eq!(guest.host.held_presses(),presses[stroke.saturating_sub(lag)..].iter().map(String::as_str).collect::<Vec<_>>(),"stroke {stroke}");
    }
    let last=views.pop().unwrap();
    guest.deliver("ink",&format!("ink-{}",presses.len()),&last);
    assert!(guest.host.held_presses().is_empty());
    assert_eq!(guest.view("ink"),last);
}

#[test]
fn refusal_and_undo_take_away_exactly_their_stroke(){
    let fixture=fixture();
    let at=&fixture["host"]["strokes"];
    let mut only=Guest::new("");
    only.paint("ink","paintBrush",&at[0]);
    only.paint("ink","paintBrush",&at[2]);
    let mut guest=Guest::new("");
    let presses=[0,1,2].map(|stroke|guest.paint("ink","paintBrush",&at[stroke]));
    guest.refused.push(("ink".into(),presses[1].clone()));
    guest.publish();
    assert_eq!(guest.view("ink"),only.view("ink"));
    guest.withdrawn.push(("ink".into(),presses[2].clone()));
    guest.publish();
    let mut first=Guest::new("");
    first.paint("ink","paintBrush",&at[0]);
    assert_eq!(guest.view("ink"),first.view("ink"));
    assert_eq!(guest.host.held_presses(),[presses[0].as_str()]);
}

#[test]
fn another_persons_picture_never_takes_my_stroke(){
    let fixture=fixture();
    let mut guest=Guest::new("");
    let press=guest.paint("ink","paintBrush",&fixture["host"]["strokes"][0]);
    let mine=guest.view("ink");
    let mut peer=vec![0;mine.len()];
    let last=peer.len()-4;
    peer[last..].copy_from_slice(&[255,0,0,255]);
    guest.name("ink","ink-peer");
    guest.deliver("ink","ink-peer",&peer);
    let view=guest.view("ink");
    assert_eq!(view[last..],[255,0,0,255]);
    assert_eq!(view[..last],mine[..last]);
    assert_eq!(guest.host.held_presses(),[press.as_str()]);
}

#[test]
fn two_layers_keep_and_end_their_own_strokes(){
    let fixture=fixture();
    let at=&fixture["host"]["strokes"];
    let mut guest=Guest::new("");
    let ink=guest.paint("ink","paintBrush",&at[0]);
    let paper=guest.paint("paper","paintBrush",&at[6]);
    let views=[guest.view("ink"),guest.view("paper")];
    guest.applied.push(("paper".into(),paper));
    guest.name("paper","paper-1");
    guest.publish();
    guest.deliver("paper","paper-1",&views[1]);
    assert_eq!(guest.host.held_presses(),[ink.as_str()]);
    assert_eq!([guest.view("ink"),guest.view("paper")],views);
}

#[test]
fn held_strokes_composite_with_their_blend_mode_and_eraser(){
    let fixture=fixture();
    let at=&fixture["host"]["strokes"];
    let mut guest=Guest::new("multiply");
    guest.paint("ink","paintBrush",&at[0]);
    let painted=guest.view("ink");
    guest.paint("ink","paintEraser",&at[0]);
    let erased=guest.view("ink");
    assert!(erased.chunks_exact(4).zip(painted.chunks_exact(4)).any(|(after,before)|after[3]<before[3]),"the eraser shows in the layer itself");
    let held=guest.composite();
    let mut published=Guest::new("multiply");
    published.deliver("ink","ink-1",&erased);
    assert_eq!(held,published.composite());
}

#[test]
fn failed_and_restarted_guests_never_leave_a_preview_behind(){
    let fixture=fixture();
    for case in fixture["lost"].as_array().unwrap(){
        let name=&case["name"];
        let mut guest=Guest::new("");
        let mut presses=std::collections::BTreeMap::<u64,String>::new();
        for step in case["steps"].as_array().unwrap(){
            if let Some(stroke)=step["paint"].as_u64(){
                presses.insert(stroke,guest.paint("ink","paintBrush",&fixture["host"]["strokes"][stroke as usize]));
                continue;
            }
            if let Some(size)=step["brush"].as_f64(){guest.host.set_brush_size(size as f32);continue;}
            if let Some(stroke)=step["reject"].as_u64(){guest.host.reject_press(&presses[&stroke]);}else{
                let publication=&step["publication"];
                let named=|list:&str|publication[list].as_array().into_iter().flatten().map(|stroke|("ink".to_owned(),presses[&stroke.as_u64().unwrap()].clone())).collect::<Vec<_>>();
                (guest.applied,guest.refused,guest.withdrawn,guest.failed)=(named("applied"),named("refused"),named("withdrawn"),named("failed"));
                guest.session=text(&publication["session"]);
                if !guest.applied.is_empty(){guest.name("ink","ink-1");}
                guest.publish();
            }
            let expected=|key:&str|step[key].as_array().unwrap().iter().map(|stroke|presses[&stroke.as_u64().unwrap()].clone()).collect::<Vec<_>>();
            assert_eq!(guest.host.held_presses(),expected("held").iter().map(String::as_str).collect::<Vec<_>>(),"{name}");
            assert_eq!(guest.host.take_paint_edit().into_iter().map(|edit|edit.press).collect::<Vec<_>>(),expected("resent"),"{name}");
            assert_eq!(guest.host.take_lost_strokes() as u64,step["lost"].as_u64().unwrap(),"{name}");
        }
    }
}

#[test]
fn a_streamed_stroke_is_sent_again_whole(){
    let mut guest=Guest::new("");
    guest.host.sync_interaction(&["ink".to_owned()],None);
    guest.host.set_active_utility("paintBrush");
    guest.host.pointer_down_screen(8.0,8.0,0);
    guest.host.pointer_up_screen(12.0,8.0);
    let whole=guest.host.take_paint_edit().unwrap();
    let mut resends=Resends::default();
    let style=(PaintTarget::Pixels,0,0,[0;4],0,0);
    let part=|phase,points:&[[f64;2]]|{let mut edit=whole.clone();edit.press="streamed".into();edit.phase=Some(phase);edit.points=points.to_vec();edit};
    resends.sent(&part("stream",&whole.points[..1]),style);
    resends.sent(&part("commit",&whole.points[1..]),style);
    let published=presses(Some(&json!({"ink":{"failed":["streamed"]}}))).unwrap();
    assert!(resends.observe(&published,style).is_empty());
    let again=resends.queue.pop_front().unwrap();
    assert_eq!((again.phase,again.points),(None,whole.points.clone()));
}
