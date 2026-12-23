//! 🧪️ The native filter against the alpha samples librsvg renders for the shared cases.
use super::*;
use crate::retirement::tests::{physical_wallet,funded_turn};
use serde_json::Value;

#[test]
fn effect_filter_matches_librsvg_samples() {
    let law:Value=serde_json::from_str(crate::text("🧩️compositing/✨️effect/🧪️tests/🔣️.json")).unwrap();
    let (width,height)=(law["width"].as_u64().unwrap() as u32,law["height"].as_u64().unwrap() as u32);
    let rect:Vec<u32>=serde_json::from_value(law["rect"].clone()).unwrap();
    let color:[u8;4]=serde_json::from_value(law["color"].clone()).unwrap();
    for case in law["cases"].as_array().unwrap(){
        let mut pixels=vec![0;(width*height*4) as usize];
        for y in rect[1]..rect[1]+rect[3]{for x in rect[0]..rect[0]+rect[2]{let at=((y*width+x)*4) as usize;pixels[at..at+4].copy_from_slice(&color);}}
        let effect=&case["effect"];
        let shadow=effect.get("shadow").map(|shadow|CompositeShadow{dx:shadow["dx"].as_f64().unwrap(),dy:shadow["dy"].as_f64().unwrap(),blur:shadow["blur"].as_f64().unwrap(),color:serde_json::from_value(shadow["color"].clone()).unwrap()});
        let mut job=EffectFilterJob::new(RasterImage{width,height,pixels},CompositeEffect{blur:effect["blur"].as_f64().unwrap(),shadow});
        let mut bank=physical_wallet();
        for _ in 0..1_000_000{if job.done(){break;}funded_turn(&mut bank,1,|work,alloc|job.advance(work,alloc)).unwrap();}
        let image=job.take().unwrap();
        for sample in case["samples"].as_array().unwrap(){
            let [x,y,alpha]:[u32;3]=serde_json::from_value(sample.clone()).unwrap();
            let actual=image.pixels[((y*width+x)*4+3) as usize];
            assert!(u32::from(actual).abs_diff(alpha)<=case["tolerance"].as_u64().unwrap() as u32,"{} at {x},{y}: {actual} against {alpha}",case["name"]);
        }
    }
}
