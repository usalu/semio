use super::*;
use super::tessellation_metadata_tests as support;

/// 🔺️ One actual triangle index row is atomic, fully priced, and never grows its admitted original buffers.
#[test]
fn original_mesh_tessellation_triangle_emission_prices_exact_atomic_output(){
    use semio_framework_3d_testing_support::observe_tessellation_system as observe;
    use semio_framework_value::{retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
    let law = support::ownership_law();let indices:[u32;3]=serde_json::from_value(law["triangleEmission"]["indices"].clone()).unwrap();
    for close_copy in law["copyGrants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize){
        let(mut job,source)=observe(||{let mut job=MeshTessellationJob::new(support::authored_source(&law));support::prepare_fixture_emission(&mut job);support::emit_fixture_corners(&mut job);job});
        let original=job.mesh.vertices.as_ptr();let out=job.output.as_ref().unwrap();let pointers=(out.indices.as_ptr(),out.face_ids.as_ptr());let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:job.next_triangle_copy_byte_demand(indices).unwrap(),maximum_capacity_bytes:job.next_triangle_capacity_byte_demand(indices,16).unwrap(),maximum_release_bytes:job.next_triangle_release_byte_demand(indices).unwrap(),maximum_depth:job.next_triangle_depth_demand(indices).unwrap()};assert_eq!(grant.maximum_copy_bytes,law["triangleEmission"]["copyBytes"].as_u64().unwrap()as usize);
        for denied in[RetainedCloneGrant {maximum_items:0,..grant},RetainedCloneGrant {maximum_copy_bytes:0,..grant},RetainedCloneGrant {maximum_copy_bytes:1,..grant},RetainedCloneGrant {maximum_copy_bytes:3,..grant},RetainedCloneGrant {maximum_copy_bytes:grant.maximum_copy_bytes-1,..grant},RetainedCloneGrant {maximum_depth:grant.maximum_depth-1,..grant}]{let(step,heap)=observe(||job.emit_triangle_step(indices,denied).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!(job.triangle_receipt.0,RetainedCloneProgress::default());assert_eq!(heap,(0,0));let out=job.output.as_ref().unwrap();assert!(out.indices.is_empty()&&out.face_ids.is_empty());assert_eq!((out.indices.as_ptr(),out.face_ids.as_ptr()),pointers);assert_eq!(job.mesh.vertices.as_ptr(),original);}
        let(step,heap)=observe(||job.emit_triangle_step(indices,grant).unwrap());assert_eq!(heap,(0,0));assert!(step.progress().fits(grant));assert_eq!(step.progress().copied_items,1);assert_eq!(step.progress().copied_bytes,grant.maximum_copy_bytes);let out=job.output.as_ref().unwrap();assert_eq!(out.indices,indices);assert_eq!(out.face_ids,[law["triangleEmission"]["faceId"].as_u64().unwrap()as u32]);assert_eq!((out.indices.as_ptr(),out.face_ids.as_ptr()),pointers);assert_eq!(job.mesh.vertices.as_ptr(),original);
        support::retire_fixture_job(job, close_copy, source, 0);
    }
}
