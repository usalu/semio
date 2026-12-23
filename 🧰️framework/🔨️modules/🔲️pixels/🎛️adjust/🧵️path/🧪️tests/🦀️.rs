//! 🧪️ The shared path rows encode to their pages and back.
use super::*;

#[test]
fn the_shared_paths_encode_and_decode(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap(){
        let points:Vec<[i32;2]>=row["points"].as_array().unwrap().iter().map(|point|[point[0].as_i64().unwrap() as i32,point[1].as_i64().unwrap() as i32]).collect();
        let pages=encode_path(&points);
        assert_eq!(pages.concat(),row["text"].as_str().unwrap(),"{}",row["name"]);
        assert_eq!(decode_path(pages.iter().map(String::as_str)).unwrap(),points,"{}",row["name"]);
    }
    for broken in fixture["broken"].as_array().unwrap(){assert!(decode_path([broken.as_str().unwrap()]).is_err(),"{broken}");}
    let long:Vec<[i32;2]>=(0..2048).map(|step|[step*19%4001,(step*step)%3989]).collect();
    let pages=encode_path(&long);
    assert!(pages.len()>1&&pages.iter().all(|page|page.len()<=PATH_PAGE_BYTES));
    assert_eq!(decode_path(pages.iter().map(String::as_str)).unwrap(),long);
}
