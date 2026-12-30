#[path = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin/viewer-visible.rs"]
mod viewer_visible;
fn main() {
    let index = vec![("rId1".into(),"Hidden first".into()),("rId2".into(),"Visible A".into()),("rId3".into(),"Deep hidden".into()),("rId4".into(),"Visible B".into())];
    let visible = [false,true,false,true];
    let projected = viewer_visible::visible_indices(&visible,index.len());
    println!("{}",projected.iter().map(usize::to_string).collect::<Vec<_>>().join(","));
    for (pin,navigator,fallback) in [(None,None,Some(3)),(Some("rId3"),Some("rId2"),Some(3)),(Some("rId2"),Some("rId4"),Some(3)),(None,Some("rId4"),Some(1)),(Some("rId1"),Some("rId3"),Some(0)),(None,None,Some(2))] {
        println!("{}",viewer_visible::resolve(&index,&visible,pin,navigator,fallback).unwrap());
    }
    assert!(viewer_visible::resolve(&index,&visible[..3],None,None,None).is_none());
    assert!(viewer_visible::resolve(&index,&[false;4],None,None,None).is_none());
}
