use super::CertifiedBrepPayload;
use semio_framework_3d_brep_engine::Brep;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::RetainedCloneGrant;

#[test]
fn certified_box_emits_each_exact_topological_edge() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("../🧫️certified-box/🔣️.json")).unwrap();
    let dims: [f64;3]=std::array::from_fn(|i|fixture["dimensions"][i].as_f64().unwrap());
    let oracle=parry3d::shape::Cuboid::new(parry3d::math::Vector::new(dims[0] as f32/2.0,dims[1] as f32/2.0,dims[2] as f32/2.0));
    let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(dims[0],dims[1],dims[2]).unwrap();
    let mut job=CertifiedBrepPayload::plan(&kernel,handle.as_str()).unwrap(); let mut output=Vec::new();
    let grant=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:1<<16, maximum_capacity_bytes:1<<20, maximum_release_bytes:1<<20, maximum_depth:256 };
    for _ in 0..100_000 {
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        let (written,progress)=result.unwrap(); assert!(progress.fits(grant)); if written {output.push(byte[0]);} if job.ready() {break;}
    }
    assert!(job.ready()); let payload:serde_json::Value=serde_json::from_slice(&output).unwrap();
    assert_eq!(payload["version"],fixture["schemaVersion"]); let edges=payload["edges"].as_array().unwrap(); assert_eq!(edges.len(),fixture["expectedEdges"].as_u64().unwrap() as usize);
    for edge in edges { let curve=&edge["curve"]; assert_eq!(curve["kind"],"line"); for t in curve["range"].as_array().unwrap() {
        let point: [f64;3]=std::array::from_fn(|i|curve["origin"][i].as_f64().unwrap()+t.as_f64().unwrap()*curve["direction"][i].as_f64().unwrap());
        for i in 0..3 { assert!(((point[i]-dims[i]/2.0).abs()-f64::from(oracle.half_extents[i])).abs()<1e-8); }
    }}
    use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedWorkPoll};
    let mut retirement=ControlledRetirement::new(job).unwrap_or_else(|_|panic!("cursor retirement"));
    while !retirement.terminal_is_empty() {
        let copy=retirement.next_copy_byte_demand().unwrap();
        let grant=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:copy, maximum_capacity_bytes:retirement.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes:retirement.next_release_byte_demand().unwrap(), maximum_depth:retirement.next_depth_demand().unwrap() };
        let (poll,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|retirement.step(copy,effect)).unwrap().unwrap();
        match poll { RetainedWorkPoll::Complete(turn) => { turn.result.unwrap(); }, RetainedWorkPoll::Pending {..} => {} }
    }
}

#[test]
fn certified_box_streams_glb_with_exact_brep_attachment() {
    use super::super::NativeGlbExport;
    let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(2.0,4.0,6.0).unwrap();
    let mut job=NativeGlbExport::plan(&kernel,handle.as_str(),0.05).unwrap(); let mut output=Vec::new();
    let grant=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:1<<16, maximum_capacity_bytes:1<<20, maximum_release_bytes:1<<20, maximum_depth:256 };
    for _ in 0..1_000_000 {
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        let (written,progress)=result.unwrap(); assert!(progress.fits(grant)); if written {output.push(byte[0]);} if job.ready() {break;}
    }
    assert!(job.ready());
    assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).unwrap().depth >= kernel.certified_solid_depth(handle.as_str()).unwrap());
    let revision=kernel.preview_validation_revision();
    let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
    assert_ne!(kernel.preview_validation_revision(),revision);
    assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
    let gltf=gltf::Gltf::from_slice(&output).unwrap(); assert_eq!(gltf.meshes().count(),1);
    let n=u32::from_le_bytes(output[12..16].try_into().unwrap()) as usize; let document:serde_json::Value=serde_json::from_slice(&output[20..20+n]).unwrap();
    let view=document["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize; let entry=&document["bufferViews"][view];
    let offset=entry["byteOffset"].as_u64().unwrap() as usize; let len=entry["byteLength"].as_u64().unwrap() as usize;
    let payload:serde_json::Value=serde_json::from_slice(&gltf.blob.unwrap()[offset..offset+len]).unwrap(); assert_eq!(payload["edges"].as_array().unwrap().len(),12);
    use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedWorkPoll};
    let mut retirement=ControlledRetirement::new(job).unwrap_or_else(|_|panic!("GLB cursor retirement"));
    while !retirement.terminal_is_empty() { let copy=retirement.next_copy_byte_demand().unwrap(); let grant=RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:copy, maximum_capacity_bytes:retirement.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes:retirement.next_release_byte_demand().unwrap(), maximum_depth:retirement.next_depth_demand().unwrap() }; let (poll,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|retirement.step(copy,effect)).unwrap().unwrap(); match poll { RetainedWorkPoll::Complete(turn) => {turn.result.unwrap();}, RetainedWorkPoll::Pending {..} => {} } }
}
