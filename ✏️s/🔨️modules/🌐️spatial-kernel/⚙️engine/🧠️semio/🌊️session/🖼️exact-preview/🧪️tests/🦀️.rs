//! 🧪️ Exact bore preview custody and bounded reads.
use super::*;
use crate::{ExactSolidJob,ExactSolidJobStep};
use semio_framework_value::retained_clone::RetainedCloneGrant;
use serde_json::Value;

fn grant()->RetainedCloneGrant {RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:32<<20,maximum_capacity_bytes:64<<20,maximum_release_bytes:128<<20,maximum_depth:4096}}
fn paid<T>(f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,ValueError>)->T{neural_engine::retirement::cold_effect(grant(),|effect|f(&mut effect.nested(grant()))).unwrap().unwrap()}
fn invoke(session:&Session,method:&str,args:&Value)->String{let result:Value=serde_json::from_str(&session.brep_invoke_json(method,&args.to_string())).unwrap();result["handle"].as_str().expect("primitive handle").to_owned()}
fn publish(session:&Session,mut job:ExactSolidJob)->String{
    let mut result=None;
    for _ in 0..100000 {if let ExactSolidJobStep::Ready(_)=paid(|effect|job.step(session,&mut result,effect)){break}}
    job.begin_close();for _ in 0..100000 {if job.terminal_is_empty(){break}paid(|effect|job.close_step(session,effect));}
    assert!(job.terminal_is_empty());result.expect("publication")
}
fn bore()->(Session,String){
    let case:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let session=Session::new();
    let stock=invoke(&session,"box",&case["stock"]);let cutter=invoke(&session,"cylinder",&case["tool"]);
    let mut placement=[[0.0;4];3];for (i,row) in placement.iter_mut().enumerate(){for (j,value) in row.iter_mut().enumerate(){*value=case["placement"][i][j].as_f64().unwrap()}}
    let mut slot=None;paid(|effect|ExactSolidJob::admit_placement(&session,&cutter,placement,&mut slot,effect));let cutter=publish(&session,slot.unwrap());
    let mut slot=None;paid(|effect|ExactSolidJob::admit(&session,&stock,&cutter,&mut slot,effect));let result=publish(&session,slot.unwrap());
    (session,result)
}
fn close(job:&mut ExactPreview,session:&Session){job.begin_close();for _ in 0..100000{if job.terminal_is_empty(){return}paid(|effect|job.close_step(session,effect));}panic!("preview retirement") }

#[test]
fn exact_bore_preview_is_claimed_chunked_and_retired(){
    let case:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let(session,handle)=bore();
    let foreign=Session::new();assert!(ExactPreview::admission_demand(&foreign,&handle).is_err());foreign.close();
    let port=session.admitted_port();let sibling=port.authority.session().unwrap();
    assert!(ExactPreview::admission_demand(sibling,&handle).is_err());
    let mut retirement=semio_os_flow::geometry::GeometryPortRetirement::new(Box::new(port));
    for _ in 0..100000 {if retirement.terminal_is_empty(){break}paid(|effect|retirement.close_step(effect));}
    assert!(retirement.terminal_is_empty());
    let mut denied=None;let zero=RetainedCloneGrant{maximum_items:0,..grant()};
    let progress=neural_engine::retirement::cold_effect(zero,|effect|ExactPreview::admit(&session,&handle,0.05,&mut denied,&mut effect.nested(zero))).unwrap().unwrap();
    assert_eq!(progress,RetainedCloneProgress::default());assert!(denied.is_none());
    let mut slot=None;paid(|effect|ExactPreview::admit(&session,&handle,0.05,&mut slot,effect));let mut job=slot.unwrap();
    let duplicate=handle.clone();assert!(job.demand(&session,&duplicate).is_err());
    assert!(job.floats(&session,&handle,ExactPreviewFloatBuffer::Positions,0,1).is_err());
    for _ in 0..100000 {if let ExactPreviewStep::Ready(_)=paid(|effect|job.step(&session,&handle,effect)){break}}
    let roles=case["roles"].as_array().unwrap();
    for (i,role) in roles.iter().enumerate(){let actual=job.face_role(&session,&handle,i).unwrap().unwrap();assert_eq!(actual,if role.as_str()==Some("stock"){BoreFaceRole::Stock}else{BoreFaceRole::Cutter});assert!(job.component_label(&session,&handle,false,i).unwrap().is_some());}
    assert_eq!(job.face_role(&session,&handle,roles.len()).unwrap(),None);
    let mut offset=0;let mut triangles=0;loop{let chunk=job.indices(&session,&handle,ExactPreviewIndexBuffer::Faces,offset,7).unwrap();if chunk.is_empty(){break}for &face in chunk{assert!(job.face_role(&session,&handle,face as usize).unwrap().is_some());}triangles+=chunk.len();offset+=chunk.len();}
    assert!(triangles>0);assert!(!job.floats(&session,&handle,ExactPreviewFloatBuffer::Edges,0,6).unwrap().is_empty());
    let collect_f=|buffer|{let mut all=Vec::new();let mut offset=0;loop{let chunk=job.floats(&session,&handle,buffer,offset,1024).unwrap();if chunk.is_empty(){break}all.extend_from_slice(chunk);offset+=chunk.len();}all};
    let collect_i=|buffer|{let mut all=Vec::new();let mut offset=0;loop{let chunk=job.indices(&session,&handle,buffer,offset,1024).unwrap();if chunk.is_empty(){break}all.extend_from_slice(chunk);offset+=chunk.len();}all};
    let positions=collect_f(ExactPreviewFloatBuffer::Positions);let normals=collect_f(ExactPreviewFloatBuffer::Normals);
    let indices=collect_i(ExactPreviewIndexBuffer::Triangles);let vertices=collect_i(ExactPreviewIndexBuffer::Vertices);
    assert_eq!(positions.len(),normals.len());assert_eq!(positions.len(),vertices.len()*3);assert_eq!(indices.len(),triangles*3);
    assert!(indices.iter().all(|&i|(i as usize)<vertices.len()&&vertices[i as usize]==u32::MAX));
    for (normal,id) in normals.chunks_exact(3).zip(vertices){let n=parry3d::na::Vector3::new(normal[0],normal[1],normal[2]);if id==u32::MAX{assert!((n.norm()-1.0).abs()<1e-5)}else{assert_eq!(n.norm(),0.0)}}
    for tri in indices.chunks_exact(3){
        let point=|i:u32|{let i=i as usize*3;parry3d::na::Vector3::new(positions[i],positions[i+1],positions[i+2])};
        let normal=|i:u32|{let i=i as usize*3;parry3d::na::Vector3::new(normals[i],normals[i+1],normals[i+2])};
        let (a,b,c)=(point(tri[0]),point(tri[1]),point(tri[2]));
        assert!((b-a).cross(&(c-a)).dot(&(normal(tri[0])+normal(tri[1])+normal(tri[2])))>0.0);
    }
    assert!(job.floats(&session,&handle,ExactPreviewFloatBuffer::Positions,0,1025).is_err());
    assert!(job.component_label(&session,&handle,true,0).unwrap().is_some());
    assert_eq!(job.edge_is_seam(&session,&handle,14).unwrap(),Some(true));
    assert_eq!(job.edge_is_seam(&session,&handle,0).unwrap(),Some(false));
    assert_eq!(job.edge_is_seam(&session,&handle,15).unwrap(),None);
    close(&mut job,&session);session.close();
}

#[test]
fn exact_preview_cancellation_retires_partial_buffers(){
    let(session,handle)=bore();let mut slot=None;paid(|effect|ExactPreview::admit(&session,&handle,0.05,&mut slot,effect));let mut job=slot.unwrap();
    for _ in 0..12{paid(|effect|job.step(&session,&handle,effect));}
    close(&mut job,&session);session.close();
}
