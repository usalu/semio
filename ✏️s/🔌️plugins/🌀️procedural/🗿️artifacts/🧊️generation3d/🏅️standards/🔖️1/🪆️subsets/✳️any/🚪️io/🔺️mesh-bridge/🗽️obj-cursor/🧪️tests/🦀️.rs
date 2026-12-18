//! 🧪️ Paid OBJ corners preserve the independent fixture and canonical serializer.
use super::*;
use semio_framework_value::{effect_fixture::with_effect,RetainedCloneGrant};

#[test]
fn paid_obj_corners_match_fixture_and_canonical_serializer() {
    let fixture: semio_framework_value::serde_json::Value=semio_framework_value::serde_json::from_str(include_str!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🗽️obj/🧪️tests/🧫️fixtures/⏱️incremental-records/🔣️.json")).unwrap();
    let flatten=|key:&str|fixture[key].as_array().unwrap().iter().flat_map(|row|row.as_array().unwrap().iter().map(|value|value.as_f64().unwrap() as f32)).collect::<Vec<_>>();
    let mut mesh=MeshData::default();mesh.positions=flatten("vertices");mesh.normals=flatten("normals");mesh.uvs=flatten("texcoords");mesh.indices=vec![0,1,2];
    let source=MeshSource{cache:7,epoch:11};let mut cursor=BasicObjMeshCursor::new(&mesh,source).unwrap().unwrap();let mut result=Vec::new();let mut turns=0;
    while !cursor.complete(){
        let d=cursor.demand();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()};let mut corner=None;
        assert_eq!(with_effect(RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..grant},1,&mut None,|effect|cursor.step(&mesh,source,&mut corner,effect).unwrap()).copied_items,0);assert!(corner.is_none());
        assert!(with_effect(grant,1,&mut None,|effect|cursor.step(&mesh,MeshSource{epoch:12,..source},&mut corner,effect)).is_err());
        assert_eq!(with_effect(grant,1,&mut None,|effect|cursor.step(&mesh,source,&mut corner,effect).unwrap()).copied_items,1);
        if let Some(corner)=corner{result.push(corner)}turns+=1;assert!(turns<100);
    }
    assert_eq!(result.len(),3);for (i,corner) in result.iter().enumerate(){
        let expected=|key:&str|fixture[key][i].as_array().unwrap().iter().map(|value|value.as_f64().unwrap()).collect::<Vec<_>>();
        assert_eq!(corner.position.to_vec(),expected("vertices"));assert_eq!(corner.normal.unwrap().to_vec(),expected("normals"));assert_eq!(corner.uv.unwrap().to_vec(),expected("texcoords"));
    }
    use semio_plugin::ArtifactSerializer;
    let snapshot=crate::semio_mesh_from_meshes(std::slice::from_ref(&mesh)).unwrap();
    let canonical=semio_framework_async::poll::resolve_ready(semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::obj::v3_0::any::SemioMeshToObj::serialize(&snapshot)).unwrap();
    assert_eq!(canonical.vertices.len(),result.len());assert_eq!(canonical.normals.len(),result.len());assert_eq!(canonical.texcoords.len(),result.len());
    for (i,corner) in result.iter().enumerate(){let v=&canonical.vertices[i];let n=&canonical.normals[i];let uv=&canonical.texcoords[i];assert_eq!([v.x,v.y,v.z],corner.position);assert_eq!([n.x,n.y,n.z],corner.normal.unwrap());assert_eq!([uv.u,uv.v],corner.uv.unwrap());}
    let d=cursor.demand();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_depth:d.depth,..Default::default()};
    assert_eq!(with_effect(RetainedCloneGrant{maximum_items:0,..grant},1,&mut None,|effect|cursor.rewind(&mesh,source,effect).unwrap()).copied_items,0);assert!(cursor.complete());
    assert_eq!(with_effect(grant,1,&mut None,|effect|cursor.rewind(&mesh,source,effect).unwrap()).copied_items,1);assert!(!cursor.complete());
}
