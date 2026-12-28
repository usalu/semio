use super::*;
use super::tessellation_metadata_tests as support;

/// 🧭️ The actual original boundary/normal/projection producer consumes its quoted scalar bytes without hidden allocations.
#[test]
fn original_mesh_tessellation_face_preparation_prices_exact_original_work(){
    use semio_framework_3d_testing_support::observe_tessellation_system as observe;
    use semio_framework_value::{retained_clone::{RetainedCloneGrant,RetainedCloneProgress}};
    let law = support::ownership_law();
    for close_copy in law["copyGrants"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize){
        let(mut job,source)=observe(||{let mut job=MeshTessellationJob::new(support::authored_source(&law));support::reserve_fixture_buffers(&mut job);job});
        let original=job.mesh.vertices.as_ptr();let pointers=(job.hes.as_ptr(),job.points.as_ptr(),job.projected.as_ptr(),job.links.as_ptr());let mut turns=0;
        while !job.face_preparation_complete(){
            let phase=job.phase;let copy=job.next_face_copy_byte_demand().unwrap();let expected=match phase{0=>0,1=>law["facePreparation"]["boundaryCopyBytes"].as_u64().unwrap()as usize,2=>law["facePreparation"]["pointCopyBytes"].as_u64().unwrap()as usize,3=>law["facePreparation"][if job.cursor+1==job.hes.len(){"normalCompletionCopyBytes"}else{"normalSumCopyBytes"}].as_u64().unwrap()as usize,4=>law["facePreparation"]["projectedF64Scalars"].as_u64().unwrap()as usize*std::mem::size_of::<f64>()+law["facePreparation"]["projectedNativeWords"].as_u64().unwrap()as usize*std::mem::size_of::<usize>(),5=>if job.scale==0.0{0}else{law["facePreparation"]["normalizedCopyBytes"].as_u64().unwrap()as usize},6=>law["facePreparation"][if job.cursor+1==job.hes.len(){"areaCompletionCopyBytes"}else{"areaCopyBytes"}].as_u64().unwrap()as usize,_=>panic!("unexpected preparation phase")};assert_eq!(copy,expected);
            let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:law["facePreparation"]["maximumCopyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:job.next_face_capacity_byte_demand(128).unwrap(),maximum_release_bytes:job.next_face_release_byte_demand().unwrap(),maximum_depth:job.next_face_depth_demand().unwrap()};
            for denied in[Some(RetainedCloneGrant {maximum_items:0,..grant}),(copy>0).then_some(RetainedCloneGrant {maximum_copy_bytes:copy.saturating_sub(1),..grant}),Some(RetainedCloneGrant {maximum_depth:grant.maximum_depth-1,..grant})].into_iter().flatten(){let cursor=(job.phase,job.cursor,job.hes.len(),job.points.len(),job.projected.len(),job.links.len(),job.done);let(step,heap)=observe(||job.prepare_face_step(denied).unwrap());assert_eq!(heap,(0,0));assert_eq!(step.progress(),RetainedCloneProgress::default());assert_eq!(job.face_receipt.0,RetainedCloneProgress::default());assert_eq!((job.phase,job.cursor,job.hes.len(),job.points.len(),job.projected.len(),job.links.len(),job.done),cursor);}
            let(step,heap)=observe(||job.prepare_face_step(grant).unwrap());assert_eq!(heap,(0,0));assert_eq!(step.progress(),job.face_receipt.0);assert_eq!(step.progress().copied_items,1);assert_eq!(step.progress().copied_bytes,copy);assert!(step.progress().fits(grant));assert_eq!(job.mesh.vertices.as_ptr(),original);assert_eq!((job.hes.as_ptr(),job.points.as_ptr(),job.projected.as_ptr(),job.links.as_ptr()),pointers);turns+=1;assert!(turns<1000);
        }
        assert_eq!(job.normal.0,serde_json::from_value::<[f32;3]>(law["facePreparation"]["normal"].clone()).unwrap());assert_eq!(job.points.iter().map(|point|point.0).collect::<Vec<_>>(),serde_json::from_value::<Vec<[f32;3]>>(law["facePreparation"]["sourcePositions"].clone()).unwrap());assert!(job.output.as_ref().unwrap().positions.is_empty());
        support::retire_fixture_job(job, close_copy, source, 0);
    }
}
