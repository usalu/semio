use super::*;
use super::tessellation_metadata_tests as support;

/// 🪢️ Exact edge-set admission precedes one atomic authored edge write on the same original owner.
#[test]
fn original_mesh_tessellation_edge_emission_prices_exact_atomic_output(){
    use semio_framework_3d_testing_support::observe_tessellation_system as observe;
    use semio_framework_value::{retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
    let law = support::ownership_law();
    for close_copy in law["copyGrants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize){
        let(mut job,source)=observe(||{let mut job=MeshTessellationJob::new(support::authored_source(&law));support::prepare_fixture_emission(&mut job);job});
        let original=job.mesh.vertices.as_ptr();let out=job.output.as_ref().unwrap();let pointers=(out.edge_positions.as_ptr(),out.edge_uvs.as_ptr(),out.edge_ids.as_ptr(),out.edge_is_seam.as_ptr());let(mut born,mut freed,mut turns)=(source.0,source.1,0);
        loop{
            let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:law["edgeEmission"]["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:job.next_edge_capacity_byte_demand(0,45).unwrap(),maximum_release_bytes:job.next_edge_release_byte_demand(0).unwrap(),maximum_depth:job.next_edge_depth_demand(0).unwrap()};
            for denied in [RetainedCloneGrant {maximum_items:0,..grant},RetainedCloneGrant {maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(1),..grant},RetainedCloneGrant {maximum_depth:grant.maximum_depth.saturating_sub(1),..grant}]{if denied==grant{continue;}let(step,heap)=observe(||job.emit_edge_step(0,denied).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!(job.edge_receipt.0,RetainedCloneProgress::default());assert_eq!(heap,(0,0));let out=job.output.as_ref().unwrap();assert!(out.edge_positions.is_empty()&&out.edge_uvs.is_empty()&&out.edge_ids.is_empty()&&out.edge_is_seam.is_empty());assert_eq!((out.edge_positions.as_ptr(),out.edge_uvs.as_ptr(),out.edge_ids.as_ptr(),out.edge_is_seam.as_ptr()),pointers);assert_eq!(job.mesh.vertices.as_ptr(),original);}
            if job.next_edge_copy_byte_demand(0).unwrap()!=0{for copy in[0,1,3,44]{let(step,heap)=observe(||job.emit_edge_step(0,RetainedCloneGrant {maximum_copy_bytes:copy,..grant}).unwrap());assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!(heap,(0,0));assert!(job.output.as_ref().unwrap().edge_positions.is_empty());}}
            let(step,heap)=observe(||job.emit_edge_step(0,grant).unwrap());let receipt=step.progress();assert_eq!(receipt,job.edge_receipt.0);assert!(receipt.fits(grant));assert_eq!(heap,(receipt.retained_capacity_bytes,receipt.released_bytes));born+=heap.0;freed+=heap.1;turns+=1;assert!(turns<100);if matches!(step,semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)){assert_eq!(receipt.copied_bytes,law["edgeEmission"]["copyBytes"].as_u64().unwrap()as usize);break;}
        }
        let out=job.output.as_ref().unwrap();assert_eq!(out.edge_positions,serde_json::from_value::<Vec<f32>>(law["edgeEmission"]["positions"].clone()).unwrap());assert_eq!(out.edge_uvs,serde_json::from_value::<Vec<f32>>(law["edgeEmission"]["uvs"].clone()).unwrap());assert_eq!(out.edge_ids,[law["edgeEmission"]["edgeId"].as_u64().unwrap()as u32]);assert_eq!(out.edge_is_seam,[law["edgeEmission"]["isSeam"].as_u64().unwrap()as u8]);assert_eq!((out.edge_positions.as_ptr(),out.edge_uvs.as_ptr(),out.edge_ids.as_ptr(),out.edge_is_seam.as_ptr()),pointers);assert_eq!(job.mesh.vertices.as_ptr(),original);
        support::retire_fixture_job(job, close_copy, (born, freed), turns);
    }
}
