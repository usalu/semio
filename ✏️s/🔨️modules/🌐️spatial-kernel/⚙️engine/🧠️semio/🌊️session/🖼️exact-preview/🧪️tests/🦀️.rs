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
    assert_eq!(job.family(&session,&handle).unwrap(),"bore");assert!(job.source_label(&session,&handle).unwrap()>0);
    let roles=case["roles"].as_array().unwrap();
    for (i,role) in roles.iter().enumerate(){let actual=job.face_source(&session,&handle,i).unwrap().unwrap();assert_eq!(actual,u8::from(role.as_str()!=Some("stock")));assert!(job.component_label(&session,&handle,false,i).unwrap().is_some());}
    assert_eq!(job.face_source(&session,&handle,roles.len()).unwrap(),None);
    let mut offset=0;let mut triangles=0;loop{let chunk=job.indices(&session,&handle,ExactPreviewIndexBuffer::Faces,offset,7).unwrap();if chunk.is_empty(){break}for &face in chunk{assert!(job.face_source(&session,&handle,face as usize).unwrap().is_some());}triangles+=chunk.len();offset+=chunk.len();}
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
    assert_eq!(job.edge_source(&session,&handle,0).unwrap(),None);
    assert_eq!(job.edge_is_feature(&session,&handle,0).unwrap(),None);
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


#[test]
fn exact_orthogonal_multicut_preview_preserves_ordered_sources_and_funded_retirement(){
    let fixture:Value=serde_json::from_str(include_str!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🧪️tests/🧫️fixtures/orthogonal-face-roles/repeated-cut.json")).unwrap();
    let session=Session::new();
    let xyz=|v:&Value| -> [f64;3] {std::array::from_fn(|i|v[i].as_f64().unwrap())};
    let open_box=|bounds:&Value| {
        let lo=xyz(&bounds["min"]);let hi=xyz(&bounds["max"]);
        let handle=invoke(&session,"box",&serde_json::json!({"width":hi[0]-lo[0],"depth":hi[1]-lo[1],"height":hi[2]-lo[2]}));
        (handle,lo)
    };
    let (mut handle,origin)=open_box(&fixture["stock"]);assert_eq!(origin,[0.0;3]);
    assert!(ExactPreview::admission_demand(&session,&handle).is_err());
    for cutter in fixture["cutters"].as_array().unwrap() {
        let (tool,[x,y,z])=open_box(cutter);
        let mut slot=None;
        paid(|effect|ExactSolidJob::admit_placement(&session,&tool,[[1.,0.,0.,x],[0.,1.,0.,y],[0.,0.,1.,z]],&mut slot,effect));
        let placed=publish(&session,slot.unwrap());
        let mut slot=None;
        paid(|effect|ExactSolidJob::admit(&session,&handle,&placed,&mut slot,effect));
        handle=publish(&session,slot.unwrap());
    }
    let foreign=Session::new();assert!(ExactPreview::admission_demand(&foreign,&handle).is_err());foreign.close();
    let mut slot=None;paid(|effect|ExactPreview::admit(&session,&handle,0.05,&mut slot,effect));let mut cancelled=slot.unwrap();
    for _ in 0..12{paid(|effect|cancelled.step(&session,&handle,effect));}
    close(&mut cancelled,&session);
    let mut slot=None;paid(|effect|ExactPreview::admit(&session,&handle,0.05,&mut slot,effect));let mut job=slot.unwrap();
    for _ in 0..100000 {if let ExactPreviewStep::Ready(_)=paid(|effect|job.step(&session,&handle,effect)){break}}
    assert_eq!(job.family(&session,&handle).unwrap(),"orthogonal");
    assert_eq!(job.cutter_count(&session,&handle).unwrap(),2);assert!(job.source_label(&session,&handle).unwrap()>0);
    let floats=|buffer|{let mut all=Vec::new();let mut offset=0;loop{let chunk=job.floats(&session,&handle,buffer,offset,1024).unwrap();if chunk.is_empty(){break}all.extend_from_slice(chunk);offset+=chunk.len();}all};
    let integers=|buffer|{let mut all=Vec::new();let mut offset=0;loop{let chunk=job.indices(&session,&handle,buffer,offset,1024).unwrap();if chunk.is_empty(){break}all.extend_from_slice(chunk);offset+=chunk.len();}all};
    let positions=floats(ExactPreviewFloatBuffer::Positions);let normals=floats(ExactPreviewFloatBuffer::Normals);
    let indices=integers(ExactPreviewIndexBuffer::Triangles);let faces=integers(ExactPreviewIndexBuffer::Faces);
    let vertices=integers(ExactPreviewIndexBuffer::Vertices);let edges=integers(ExactPreviewIndexBuffer::Edges);
    assert!(!indices.is_empty());assert_eq!(positions.len(),normals.len());assert_eq!(positions.len(),vertices.len()*3);
    assert_eq!(indices.len(),faces.len()*3);assert!(positions.len()<=8192 && indices.len()<=8192);
    let mut areas=[0.0f64;3];let mut volume=0.0f64;
    for (tri,face) in indices.chunks_exact(3).zip(faces){
        let point=|id:u32|{let at=id as usize*3;parry3d::na::Vector3::new(positions[at] as f64,positions[at+1] as f64,positions[at+2] as f64)};
        let (a,b,c)=(point(tri[0]),point(tri[1]),point(tri[2]));
        let area=(b-a).cross(&(c-a)).norm()/2.0;
        let role=job.face_source(&session,&handle,face as usize).unwrap().unwrap();
        areas[usize::from(role)]+=area;
        volume+=a.dot(&b.cross(&c))/6.0;
        let label=job.component_label(&session,&handle,false,face as usize).unwrap().unwrap();
        assert!(label.parse::<u64>().unwrap()>0);assert_eq!(job.component_label(&session,&handle,false,face as usize).unwrap(),Some(label));
    }
    assert!((volume-fixture["expected"]["volume"].as_f64().unwrap()).abs()<1e-5);
    for (source,area) in areas.into_iter().enumerate(){assert!((area-fixture["expected"]["areas"][source].as_f64().unwrap()).abs()<1e-5);}
    let expected_edges = {
        let kernel = session.kernel().try_lock().unwrap();
        let body = kernel.tessellation_body();
        let mut expected = std::collections::BTreeMap::new();
        for (edge_id, edge) in body.edges.iter() {
            let sides: Vec<_> = body.coedges.iter().filter(|(_, coedge)| coedge.edge == edge_id)
                .filter_map(|(_, coedge)| body.loops.get(coedge.loop_id))
                .filter_map(|ring| body.faces.get(ring.face))
                .filter_map(|face| {
                    let role = kernel.live_orthogonal_cut_face_source(&handle, face.label.0)?;
                    let normal = body.surfaces.get(face.surface)?.normal(0.0, 0.0)?;
                    Some((role, if face.flipped { -normal } else { normal }))
                }).collect();
            if sides.len() == 2 {
                let source = sides[0].0.max(sides[1].0);
                let feature = sides[0].1.dot(sides[1].1) < 1.0 - 1e-10;
                expected.insert(edge.label.0, (source, feature));
            }
        }
        expected
    };
    assert!(!expected_edges.is_empty());
    for edge in edges {
        assert_eq!(job.edge_is_seam(&session,&handle,edge as usize).unwrap(),Some(false));
        let label = job.component_label(&session,&handle,true,edge as usize).unwrap().unwrap().parse::<u64>().unwrap();
        let expected = expected_edges.get(&label).unwrap();
        assert_eq!(job.edge_source(&session,&handle,edge as usize).unwrap(),Some(expected.0));
        assert_eq!(job.edge_is_feature(&session,&handle,edge as usize).unwrap(),Some(expected.1));
    }
    assert_eq!(job.edge_source(&session,&handle,usize::MAX).unwrap(),None);
    assert_eq!(job.edge_is_feature(&session,&handle,usize::MAX).unwrap(),None);
    assert!(job.floats(&session,&handle,ExactPreviewFloatBuffer::Positions,0,1025).is_err());
    session.dispose_geometry(&handle).unwrap();
    assert!(job.face_source(&session,&handle,0).is_err());assert!(job.edge_source(&session,&handle,0).is_err());assert!(job.edge_is_feature(&session,&handle,0).is_err());assert!(job.family(&session,&handle).is_err());assert!(job.source_label(&session,&handle).is_err());assert!(job.cutter_count(&session,&handle).is_err());
    close(&mut job,&session);session.close();
}

#[test]
fn exact_sphere_preview_owns_faces_and_analytic_rim(){
    let law:Value=serde_json::from_str(include_str!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/sphere-cut-law.json")).unwrap();
    let session=Session::new();
    let stock=invoke(&session,"sphere",&serde_json::json!({"radius":law["radius"]}));
    let tool=invoke(&session,"sphere",&serde_json::json!({"radius":law["radius"]}));
    let xyz=|v:&Value| -> [f64;3] {std::array::from_fn(|i|v[i].as_f64().unwrap())};
    let [x,y,z]=xyz(&law["toolCenter"]);
    let mut slot=None;paid(|effect|ExactSolidJob::admit_placement(&session,&tool,[[1.,0.,0.,x],[0.,1.,0.,y],[0.,0.,1.,z]],&mut slot,effect));
    let tool=publish(&session,slot.unwrap());
    let mut slot=None;paid(|effect|ExactSolidJob::admit(&session,&stock,&tool,&mut slot,effect));
    let handle=publish(&session,slot.unwrap());
    let foreign=Session::new();assert!(ExactPreview::admission_demand(&foreign,&handle).is_err());foreign.close();
    let mut slot=None;paid(|effect|ExactPreview::admit(&session,&handle,0.05,&mut slot,effect));let mut cancelled=slot.unwrap();
    for _ in 0..12{paid(|effect|cancelled.step(&session,&handle,effect));}close(&mut cancelled,&session);
    let mut slot=None;paid(|effect|ExactPreview::admit(&session,&handle,0.05,&mut slot,effect));let mut job=slot.unwrap();
    let duplicate=handle.clone();assert!(job.demand(&session,&duplicate).is_err());
    for _ in 0..100000 {if let ExactPreviewStep::Ready(_)=paid(|effect|job.step(&session,&handle,effect)){break}}
    assert_eq!(job.family(&session,&handle).unwrap(),"sphere");assert_eq!(job.cutter_count(&session,&handle).unwrap(),1);
    assert_eq!(job.face_source(&session,&handle,0).unwrap(),Some(0));assert_eq!(job.face_source(&session,&handle,1).unwrap(),Some(1));
    assert_eq!(job.face_source(&session,&handle,2).unwrap(),None);
    let rim=job.sphere_rim(&session,&handle).unwrap();let center=xyz(&law["rimCenter"]);
    for i in 0..3{assert!((rim[i+1]-center[i]).abs()<1e-10)}
    let axis=parry3d::na::Vector3::new(rim[4],rim[5],rim[6]);assert!((axis.norm()-1.).abs()<1e-10);
    assert!((rim[7]*rim[7]-law["rimRadiusSquared"].as_f64().unwrap()).abs()<1e-10);
    let edge=rim[0] as usize;assert_eq!(job.edge_is_seam(&session,&handle,edge).unwrap(),Some(false));
    assert!(job.component_label(&session,&handle,true,edge).unwrap().is_some());
    let mut n=0;while job.component_label(&session,&handle,true,n).unwrap().is_some(){assert_eq!(job.edge_is_seam(&session,&handle,n).unwrap(),Some(n!=edge));n+=1;}assert!(n>1);
    assert!(job.indices(&session,&handle,ExactPreviewIndexBuffer::Edges,0,1024).unwrap().contains(&(edge as u32)));
    session.dispose_geometry(&handle).unwrap();assert!(job.sphere_rim(&session,&handle).is_err());assert!(job.face_source(&session,&handle,0).is_err());
    close(&mut job,&session);session.close();
}


#[test]
fn exact_through_bore_chains_preserve_topology_volume_and_ordered_sources() {
    let fixtures: Value = serde_json::from_str(include_str!("../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🧱️certified-boundaries/🕳️multi-bore-boundary/cases.json")).unwrap();
    let cases = fixtures.as_array().unwrap().iter().filter(|case| {
        case["accepted"].as_bool() == Some(true) && case["profiles"].as_array().unwrap().len() > 1
    });
    for case in cases {
        let session = Session::new();
        let dimensions = |axis: usize| case["dimensions"][axis].as_f64().unwrap();
        let mut handle = invoke(&session, "box", &serde_json::json!({"width": dimensions(0), "depth": dimensions(1), "height": dimensions(2)}));
        let profiles = case["profiles"].as_array().unwrap();
        for profile in profiles {
            let x = profile[0].as_f64().unwrap();
            let y = profile[1].as_f64().unwrap();
            let cutter = invoke(&session, "cylinder", &serde_json::json!({"radius": profile[2], "height": dimensions(2) + 2.0}));
            let mut slot = None;
            paid(|effect| ExactSolidJob::admit_placement(&session, &cutter, [[1.,0.,0.,x],[0.,1.,0.,y],[0.,0.,1.,-1.]], &mut slot, effect));
            let cutter = publish(&session, slot.take().unwrap());
            paid(|effect| ExactSolidJob::admit(&session, &handle, &cutter, &mut slot, effect));
            handle = publish(&session, slot.take().unwrap());
        }
        let volume = session.original_primitive_volume(&handle).unwrap().unwrap();
        assert!((volume - case["volume"].as_f64().unwrap()).abs() < 1e-10);
        {
            let kernel = session.kernel().try_lock().unwrap();
            let (id, count) = kernel.live_multi_bore_preview(&handle).unwrap();
            assert_eq!(usize::from(count), profiles.len());
            let body = kernel.tessellation_body();
            let solid = body.solids.get(id).unwrap();
            let shell = body.shells.get(solid.outer).unwrap();
            assert_eq!(shell.faces.len(), 6 + profiles.len());
            let faces: Vec<_> = shell.faces.iter().map(|&face| body.faces.get(face).unwrap()).collect();
            for cap in &faces[..2] { assert_eq!(cap.inners.len(), profiles.len()); }
            for (index, face) in faces.iter().enumerate() {
                let expected = if index < 6 { 0 } else { (index - 5) as u8 };
                assert_eq!(kernel.live_multi_bore_face_source(&handle, face.label.0), Some(expected));
            }
            let first_label = faces[0].label.0 - (20 + 5 * profiles.len()) as u64;
            for (index, profile) in profiles.iter().enumerate() {
                let actual = kernel.multi_bore_profile(id, first_label, profiles.len(), index).unwrap();
                assert_eq!(actual, ([profile[0].as_f64().unwrap(), profile[1].as_f64().unwrap()], profile[2].as_f64().unwrap()));
            }
            let mut rims = vec![0; profiles.len()];
            for (_, edge) in body.edges.iter() {
                if let Some((source, true)) = kernel.live_multi_bore_edge_roles(&handle, edge.label.0) {
                    if source != 0 { rims[usize::from(source - 1)] += 1; }
                }
            }
            assert_eq!(rims, vec![2; profiles.len()]);
        }
        session.close();
    }
}
