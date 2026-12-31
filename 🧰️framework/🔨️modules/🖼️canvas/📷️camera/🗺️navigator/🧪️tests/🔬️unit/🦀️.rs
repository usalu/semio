//! 🧪️ Navigator layout, drags and keys against the shared cases.
use super::*;
use serde_json::Value;

fn number(value:&Value)->f64 { value.as_f64().unwrap() }
fn array<const N:usize>(value:&Value)->[f64;N] { std::array::from_fn(|i|number(&value[i])) }
fn camera(value:&Value)->RotatedCamera { RotatedCamera { x:number(&value["x"]), y:number(&value["y"]), zoom:number(&value["zoom"]), degrees:number(&value["degrees"]) } }
fn near(actual:&[f64], expected:&[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (a,b) in actual.iter().zip(expected) { assert!((a-b).abs() <= 1e-6 * b.abs().max(1.0), "{actual:?} != {expected:?}"); }
}

#[test]
fn layouts_drags_and_keys_match_the_shared_cases() {
    let fixture:Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let view=camera(&fixture["view"]);
    let viewport=array(&fixture["viewport"]);
    let content=Some(array(&fixture["content"]));
    let layout=navigator_layout(content,&view,viewport,array(&fixture["map"]),number(&fixture["padding"]));
    for (actual,expected) in navigator_view(&layout,&view,viewport).iter().zip(fixture["polygon"].as_array().unwrap()) { near(actual,&array::<2>(expected)); }
    for row in fixture["drag"].as_array().unwrap() {
        let (pressed,drag)=navigator_press(layout,&view,viewport,array(&row["from"]));
        let moved=navigator_drag(&drag,&pressed,array(&row["to"]));
        near(&[moved.x,moved.y],&array::<2>(&row["center"]));
    }
    for row in fixture["keys"].as_array().unwrap() {
        let next=navigator_key(content,&view,viewport,row[0].as_str().unwrap(),row[1].as_bool().unwrap()).unwrap();
        near(&[next.x,next.y],&[number(&row[2]),number(&row[3])]);
    }
    assert_eq!(navigator_key(None,&view,viewport,"Home",false),None);
    assert_eq!(navigator_key(content,&view,viewport,"Escape",false),None);
    for degrees in fixture["degrees"].as_array().unwrap() {
        let rotated=RotatedCamera { degrees:number(degrees), ..view };
        for (key,shift,dx,dy) in [("ArrowRight",false,0.1,0.0),("ArrowUp",true,0.0,-0.5)] {
            let next=navigator_key(content,&rotated,viewport,key,shift).unwrap();
            let screen=crate::rotation::document_to_screen(rotated,viewport,[next.x,next.y]);
            near(&screen,&[viewport[0]*(0.5+dx),viewport[1]*(0.5+dy)]);
        }
    }
}
