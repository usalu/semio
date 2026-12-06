//! 🧪️ Checks the pinned catalogue against the portable Python-authored record bytes.

use super::*;
use serde_json::json;
use std::cell::Cell;

#[test]
fn whole_pinned_catalogue_requires_every_authenticated_record() {
    let fixture:Value=serde_json::from_str(include_str!("pinned-records.json")).unwrap();
    let expected:Value=serde_json::from_str(include_str!("catalogue.json")).unwrap();
    let source=fixture["closed"]["json"].as_str().unwrap().as_bytes();
    let digest=fixture["closed"]["digest"].as_str().unwrap();
    let records=fixture["records"].as_array().unwrap();
    let manifest:Value=serde_json::from_slice(source).unwrap();
    let selection=json!({"kind":"all"});
    let reads=Cell::new(0);
    let damage=Cell::new(usize::MAX);
    let cancelled=Cell::new(false);
    let read=|path:&str,_|{
        let count=reads.get();reads.set(count+1);
        if path==format!("snapshots/{digest}.json") { return Ok(source.to_vec()); }
        let row=records.iter().find(|row|path==format!("snapshots/{}.gz",row["digest"].as_str().unwrap())).ok_or(75)?;
        let hex=row["hex"].as_str().unwrap();
        let mut bytes:Vec<_>=(0..hex.len()).step_by(2).map(|pos|u8::from_str_radix(&hex[pos..pos+2],16).unwrap()).collect();
        if count==damage.get() { bytes[0]^=1; }
        Ok(bytes)
    };
    for (view,key) in [(View::Projects,"projects"),(View::Targets,"targets")] {
        reads.set(0);
        let result=project(digest,&selection,view,&read,&||cancelled.get()).ok().unwrap();
        let Document::Names(names)=result.document else { panic!("catalogue names expected"); };
        assert_eq!(json!(names),expected[key]);
        assert_eq!(result.unavailable,manifest["graph"]["unavailable"]);
        assert_eq!(reads.get(),records.len()+1);
    }
    for record in 1..=records.len() {
        reads.set(0);damage.set(record);
        assert_eq!(project(digest,&selection,View::Projects,&read,&||false).err(),Some(75));
    }
    reads.set(0);
    assert_eq!(project(digest,&json!({"kind":"owners"}),View::Projects,&read,&||false).err(),Some(75));
    assert_eq!(reads.get(),1);
    reads.set(0);cancelled.set(true);
    assert_eq!(project(digest,&selection,View::Targets,&read,&||cancelled.get()).err(),Some(130));
    assert_eq!(reads.get(),0);
}

#[test]
fn selected_project_verifies_other_records_and_preserves_original_key_order() {
    let source:Value=serde_json::from_str(include_str!("catalogue.json")).unwrap();
    let fixture:Value=serde_json::from_str(include_str!("pinned-records.json")).unwrap();
    let project_record=&source["project"];
    let owner=project_record["owner"].as_str().unwrap();
    let digest=project_record["digest"].as_str().unwrap();
    let manifest=project_record["manifest"].as_str().unwrap();
    let manifest_value:Value=serde_json::from_str(manifest).unwrap();
    let selection=&manifest_value["graph"]["admission"]["selection"];
    let records=fixture["records"].as_array().unwrap();
    let read_count=Cell::new(0);
    let broken=Cell::new(false);
    let read=|path:&str,_|{
        read_count.set(read_count.get()+1);
        if path==format!("snapshots/{digest}.json") { return Ok(manifest.as_bytes().to_vec()); }
        let row=records.iter().find(|row|path==format!("snapshots/{}.gz",row["digest"].as_str().unwrap())).ok_or(75)?;
        let hex=row["hex"].as_str().unwrap();
        let mut bytes:Vec<_>=(0..hex.len()).step_by(2).map(|pos|u8::from_str_radix(&hex[pos..pos+2],16).unwrap()).collect();
        if broken.get() && path.contains(manifest_value["dependencies"][0].as_str().unwrap()) { bytes[0]^=1; }
        Ok(bytes)
    };
    let answer=project(digest,selection,View::Project(owner),&read,&||false).ok().unwrap();
    let Document::Json(document)=answer.document else { panic!("project expected"); };
    assert_eq!(document,project_record["document"].as_str().unwrap().as_bytes());
    assert_eq!(read_count.get(),records.len()+1);
    assert_eq!(project(digest,&json!({"kind":"owners","projects":["alpha"],"exclude":[]}),View::Project("alpha"),&read,&||false).err(),Some(75));
    broken.set(true);
    assert_eq!(project(digest,selection,View::Project(owner),&read,&||false).err(),Some(75));
}

#[test]
fn whole_pinned_graph_preserves_the_original_json_and_declines_ambiguous_frames() {
    let source:Value=serde_json::from_str(include_str!("graph.json")).unwrap();
    let fixture:Value=serde_json::from_str(include_str!("pinned-records.json")).unwrap();
    let records=fixture["records"].as_array().unwrap();
    for row in source.as_array().unwrap() {
        let digest=row["digest"].as_str().unwrap();
        let manifest=row["manifest"].as_str().unwrap().as_bytes();
        let read=|path:&str,_|{
            if path==format!("snapshots/{digest}.json") { return Ok(manifest.to_vec()); }
            let row=records.iter().find(|row|path==format!("snapshots/{}.gz",row["digest"].as_str().unwrap())).ok_or(75)?;
            let hex=row["hex"].as_str().unwrap();
            Ok((0..hex.len()).step_by(2).map(|pos|u8::from_str_radix(&hex[pos..pos+2],16).unwrap()).collect())
        };
        let selection=json!({"kind":"all"});
        let answer=project(digest,&selection,View::Graph(16384),&read,&||false);
        if let Some(expected)=row["output"].as_str() {
            let Document::Json(actual)=answer.ok().unwrap().document else { panic!("whole graph expected"); };
            assert_eq!(actual,expected.as_bytes(),"{row}");
            assert_eq!(project(digest,&selection,View::Graph(expected.len()-1),&read,&||false).err(),Some(75));
        } else {
            assert_eq!(answer.err(),Some(75),"{row}");
        }
    }
}
