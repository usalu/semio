use super::*;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::RetainedCloneGrant;

#[test]
fn native_box_vertex_fragment_preserves_reached_records_and_rejects_revision_change() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️certified-box/🔣️.json")).unwrap();
    let dims:[f64;3]=std::array::from_fn(|i|fixture["dimensions"][i].as_f64().unwrap());
    let oracle=parry3d::shape::Cuboid::new(parry3d::math::Vector::new(dims[0] as f32/2.0,dims[1] as f32/2.0,dims[2] as f32/2.0));
    let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(dims[0],dims[1],dims[2]).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap(); let mut output=Vec::new();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        let (written,progress)=result.unwrap(); assert!(progress.fits(grant)); if written {output.push(byte[0]);} if job.ready() {break;}
    }
    assert!(job.ready()); assert_eq!(output.last(),Some(&b'}'));
    let value:serde_json::Value=serde_json::from_slice(&output).unwrap();
    assert_eq!(value["format"],"SEMIO_brep"); assert_eq!(value["version"],2);
    let vertices=value["vertices"].as_array().unwrap(); assert_eq!(vertices.len(),8);
    for (i,record) in vertices.iter().enumerate() {
        let (p,tol,label)=job.reach.vertex(&kernel,handle.as_str(),i).unwrap();
        assert_eq!(record["label"],label.to_string()); assert_eq!(record["tolerance"].as_f64().unwrap(),tol);
        for axis in 0..3 {let value=record["position"][axis].as_f64().unwrap(); assert_eq!(value,p[axis]); assert!(((value-dims[axis]/2.0).abs()-f64::from(oracle.half_extents[axis])).abs()<1e-8);}
    }
    let curves=value["curves3"].as_array().unwrap(); assert_eq!(curves.len(),12);
    for (i,record) in curves.iter().enumerate() {
        let curve=job.reach.curve3(&kernel,handle.as_str(),i).unwrap();
        let semio_framework_3d_brep_representation::curve::Curve3::Line {origin,dir}=curve else {panic!("box curve is not a line")};
        assert_eq!(record["kind"],"line");
        for (axis,(origin,direction)) in [origin.x,origin.y,origin.z].into_iter().zip([dir.x,dir.y,dir.z]).enumerate() {assert_eq!(record["origin"][axis].as_f64().unwrap(),origin); assert_eq!(record["direction"][axis].as_f64().unwrap(),direction);}
    }
    let trims=value["curves2"].as_array().unwrap(); assert_eq!(trims.len(),job.reach.curve2_count(&kernel,handle.as_str()).unwrap());
    for (i,record) in trims.iter().enumerate() {
        let semio_framework_3d_brep_representation::curve::Curve2::Line {origin,dir}=job.reach.curve2(&kernel,handle.as_str(),i).unwrap() else {panic!("box trim is not a line")};
        assert_eq!(record["kind"],"line");
        for (axis,(origin,direction)) in [origin.x,origin.y].into_iter().zip([dir.x,dir.y]).enumerate() {assert_eq!(record["origin"][axis].as_f64().unwrap(),origin); assert_eq!(record["direction"][axis].as_f64().unwrap(),direction);}
    }
    let edges=value["edges"].as_array().unwrap(); assert_eq!(edges.len(),12);
    for (i,record) in edges.iter().enumerate() {
        let e=job.reach.edge(&kernel,handle.as_str(),i).unwrap();
        assert_eq!(record["label"],e.label.0.to_string()); assert_eq!(record["tolerance"].as_f64().unwrap(),e.tol.0);
        assert_eq!(record["range"][0].as_f64().unwrap(),e.range.0); assert_eq!(record["range"][1].as_f64().unwrap(),e.range.1);
        let curve=record["curve"].as_u64().unwrap() as usize; let start=record["start"].as_u64().unwrap() as usize; let end=record["end"].as_u64().unwrap() as usize;
        let (p0,_,_)=job.reach.vertex(&kernel,handle.as_str(),start).unwrap(); let (p1,_,_)=job.reach.vertex(&kernel,handle.as_str(),end).unwrap();
        assert_eq!(p0,[kernel.tessellation_body().vertices.get(e.v0).unwrap().position.x,kernel.tessellation_body().vertices.get(e.v0).unwrap().position.y,kernel.tessellation_body().vertices.get(e.v0).unwrap().position.z]);
        assert_eq!(p1,[kernel.tessellation_body().vertices.get(e.v1).unwrap().position.x,kernel.tessellation_body().vertices.get(e.v1).unwrap().position.y,kernel.tessellation_body().vertices.get(e.v1).unwrap().position.z]);
        assert_eq!(job.reach.curve3(&kernel,handle.as_str(),curve).unwrap(),kernel.tessellation_body().curves3.get(e.curve).unwrap());
    }
    let loops=value["loops"].as_array().unwrap(); assert_eq!(loops.len(),6);
    for (i,record) in loops.iter().enumerate() {
        let (_,native)=job.reach.ring(&kernel,handle.as_str(),i).unwrap(); let mut current=native.first;
        for item in record["coedges"].as_array().unwrap() {
            let co=kernel.tessellation_body().coedges.get(current).unwrap();
            assert_eq!(item["forward"].as_bool().unwrap(),co.forward);
            assert_eq!(item["range"][0].as_f64().unwrap(),co.prange.0); assert_eq!(item["range"][1].as_f64().unwrap(),co.prange.1);
            let edge=item["edge"].as_u64().unwrap() as usize; let pcurve=item["pcurve"].as_u64().unwrap() as usize;
            assert_eq!(job.reach.edge(&kernel,handle.as_str(),edge).unwrap(),kernel.tessellation_body().edges.get(co.edge).unwrap());
            assert_eq!(job.reach.curve2(&kernel,handle.as_str(),pcurve).unwrap(),kernel.tessellation_body().curves2.get(co.pcurve.unwrap()).unwrap()); current=co.next;
        }
        assert_eq!(current,native.first);
    }
    let faces=value["faces"].as_array().unwrap(); assert_eq!(faces.len(),6);
    for (i,record) in faces.iter().enumerate() {
        let face=job.reach.face(&kernel,handle.as_str(),i).unwrap(); assert_eq!(record["label"],face.label.0.to_string()); assert_eq!(record["flipped"].as_bool().unwrap(),face.flipped); assert_eq!(record["tolerance"].as_f64().unwrap(),face.tol.0);
        assert_eq!(job.reach.surface(&kernel,handle.as_str(),record["surface"].as_u64().unwrap() as usize).unwrap(),kernel.tessellation_body().surfaces.get(face.surface).unwrap());
        assert_eq!(job.reach.ring(&kernel,handle.as_str(),record["outer"].as_u64().unwrap() as usize).unwrap().0,face.outer.unwrap());
        assert_eq!(record["inners"].as_array().unwrap().len(),face.inners.len());
    }
    let shells=value["shells"].as_array().unwrap(); assert_eq!(shells.len(),1);
    for (i,record) in shells.iter().enumerate() {
        let (_,shell)=job.reach.shell(&kernel,handle.as_str(),i).unwrap(); assert_eq!(record["label"],shell.label.0.to_string());
        let refs=record["faces"].as_array().unwrap(); assert_eq!(refs.len(),shell.faces.len());
        for (reference,id) in refs.iter().zip(&shell.faces) {let face=job.reach.face(&kernel,handle.as_str(),reference.as_u64().unwrap() as usize).unwrap(); assert_eq!(face,kernel.tessellation_body().faces.get(*id).unwrap());}
    }
    let solids=value["solids"].as_array().unwrap(); assert_eq!(solids.len(),1);
    for (i,record) in solids.iter().enumerate() {
        let solid=job.reach.solid(&kernel,handle.as_str(),i).unwrap(); assert_eq!(record["label"],solid.label.0.to_string());
        assert_eq!(job.reach.shell(&kernel,handle.as_str(),record["outer"].as_u64().unwrap() as usize).unwrap().0,solid.outer);
        let refs=record["inners"].as_array().unwrap(); assert_eq!(refs.len(),solid.inners.len());
        for (reference,id) in refs.iter().zip(&solid.inners) {assert_eq!(job.reach.shell(&kernel,handle.as_str(),reference.as_u64().unwrap() as usize).unwrap().0,*id);}
    }
    let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
    assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
}

#[test]
fn native_cylinder_curve_fragment_preserves_circle_frames() {
    use semio_framework_3d_brep_representation::curve::Curve3;
    let mut kernel=Brep::new(); let handle=kernel.cylinder_prim_sync(2.0,3.0).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap(); let mut output=Vec::new();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        let (written,progress)=result.unwrap(); assert!(progress.fits(grant)); if written {output.push(byte[0]);} if job.ready() {break;}
    }
    assert!(job.ready()); assert_eq!(output.last(),Some(&b'}'));
    let value:serde_json::Value=serde_json::from_slice(&output).unwrap(); let mut circles=0;
    for (i,record) in value["curves3"].as_array().unwrap().iter().enumerate() {
        if let Curve3::Circle {frame,radius}=job.reach.curve3(&kernel,handle.as_str(),i).unwrap() {
            circles+=1; assert_eq!(record["kind"],"circle"); assert_eq!(record["radius"].as_f64().unwrap(),*radius);
            for (key,values) in [("origin",[frame.origin.x,frame.origin.y,frame.origin.z]),("x",[frame.x.x,frame.x.y,frame.x.z]),("y",[frame.y.x,frame.y.y,frame.y.z]),("z",[frame.z.x,frame.z.y,frame.z.z])] {
                for (axis,value) in values.into_iter().enumerate() {assert_eq!(record["frame"][key][axis].as_f64().unwrap(),value);}
            }
        }
    }
    let trims=value["curves2"].as_array().unwrap(); assert_eq!(trims.len(),job.reach.curve2_count(&kernel,handle.as_str()).unwrap());
    let mut trim_circles=0;
    for (i,record) in trims.iter().enumerate() {
        use semio_framework_3d_brep_representation::curve::Curve2;
        match job.reach.curve2(&kernel,handle.as_str(),i).unwrap() {
            Curve2::Line {origin,dir}=>{assert_eq!(record["kind"],"line"); for (axis,(a,b)) in [origin.x,origin.y].into_iter().zip([dir.x,dir.y]).enumerate() {assert_eq!(record["origin"][axis].as_f64().unwrap(),a); assert_eq!(record["direction"][axis].as_f64().unwrap(),b);}},
            Curve2::Circle {center,radius}=>{trim_circles+=1; assert_eq!(record["kind"],"circle"); assert_eq!(record["radius"].as_f64().unwrap(),*radius); for (axis,a) in [center.x,center.y].into_iter().enumerate() {assert_eq!(record["center"][axis].as_f64().unwrap(),a);}},
            _=>panic!("unsupported trim"),
        }
    }
    assert!(circles>0); assert!(trim_circles>0);
}

#[test]
fn curve_stream_rejects_revision_change_before_emitting_the_next_byte() {
    let mut kernel=Brep::new(); let handle=kernel.cylinder_prim_sync(2.0,3.0).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        if matches!(job.phase,Phase::Curves) && job.at<job.len {break}
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        assert!(result.unwrap().1.fits(grant));
    }
    assert!(matches!(job.phase,Phase::Curves) && job.at<job.len);
    let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
    assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
}

#[test]
fn trim_stream_rejects_revision_change_before_emitting_the_next_byte() {
    let mut kernel=Brep::new(); let handle=kernel.cylinder_prim_sync(2.0,3.0).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        if matches!(job.phase,Phase::Trims) && job.at<job.len {break}
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        assert!(result.unwrap().1.fits(grant));
    }
    assert!(matches!(job.phase,Phase::Trims) && job.at<job.len);
    let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
    assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
}

#[test]
fn native_analytic_surfaces_preserve_reached_frames_and_parameters() {
    use semio_framework_3d_brep_representation::surface::Surface;
    for primitive in 0..5 {
        let mut kernel=Brep::new();
        let handle=match primitive {0=>kernel.box_prim_sync(2.0,3.0,4.0),1=>kernel.cylinder_prim_sync(2.0,3.0),2=>kernel.cone_prim_sync(2.0,3.0),3=>kernel.sphere_prim_sync(2.0),_=>kernel.torus_prim_sync(3.0,1.0)}.unwrap();
        let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap(); let mut output=Vec::new();
        let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
        for _ in 0..100_000 {
            if matches!(job.phase,Phase::EdgeBegin) && job.at==job.len {break}
            let mut byte=[0];
            let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
            let (written,progress)=result.unwrap(); assert!(progress.fits(grant)); if written {output.push(byte[0]);} if job.ready() {break;}
        }
        assert!(matches!(job.phase,Phase::EdgeBegin) && job.at==job.len); output.extend_from_slice(b"]}");
        let value:serde_json::Value=serde_json::from_slice(&output).unwrap();
        let surfaces=value["surfaces"].as_array().unwrap(); assert_eq!(surfaces.len(),job.reach.surface_count(&kernel,handle.as_str()).unwrap());
        let mut found=false;
        for (i,record) in surfaces.iter().enumerate() {
            let surface=job.reach.surface(&kernel,handle.as_str(),i).unwrap();
            let (kind,frame)=match surface {
                Surface::Plane {frame}=>("plane",frame),
                Surface::Cylinder {frame,radius}=>{assert_eq!(record["radius"].as_f64().unwrap(),*radius); ("cylinder",frame)},
                Surface::Cone {frame,half_angle}=>{assert_eq!(record["halfAngle"].as_f64().unwrap(),*half_angle); ("cone",frame)},
                Surface::Sphere {frame,radius}=>{assert_eq!(record["radius"].as_f64().unwrap(),*radius); ("sphere",frame)},
                Surface::Torus {frame,major_radius,minor_radius}=>{assert_eq!(record["majorRadius"].as_f64().unwrap(),*major_radius); assert_eq!(record["minorRadius"].as_f64().unwrap(),*minor_radius); ("torus",frame)},
                _=>panic!("unsupported surface"),
            };
            assert_eq!(record["kind"],kind); found|=kind==["plane","cylinder","cone","sphere","torus"][primitive];
            for (key,values) in [("origin",[frame.origin.x,frame.origin.y,frame.origin.z]),("x",[frame.x.x,frame.x.y,frame.x.z]),("y",[frame.y.x,frame.y.y,frame.y.z]),("z",[frame.z.x,frame.z.y,frame.z.z])] {
                for (axis,value) in values.into_iter().enumerate() {assert_eq!(record["frame"][key][axis].as_f64().unwrap(),value);}
            }
        }
        assert!(found);
    }
}

#[test]
fn surface_stream_rejects_revision_change_before_emitting_the_next_byte() {
    let mut kernel=Brep::new(); let handle=kernel.cylinder_prim_sync(2.0,3.0).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        if matches!(job.phase,Phase::Surfaces) && job.at<job.len {break}
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        assert!(result.unwrap().1.fits(grant));
    }
    assert!(matches!(job.phase,Phase::Surfaces) && job.at<job.len);
    let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
    assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
}

#[test]
fn edge_rank_scan_rejects_changed_revision() {
    let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(2.0,3.0,4.0).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        if matches!(job.phase,Phase::EdgeScan) {break}
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        assert!(result.unwrap().1.fits(grant));
    }
    assert!(matches!(job.phase,Phase::EdgeScan));
    let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
    assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
}

#[test]
fn native_sphere_poles_are_marked_only_with_constructor_provenance() {
    let mut kernel=Brep::new(); let handle=kernel.sphere_prim_sync(2.0).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap(); let mut output=Vec::new();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        let (written,progress)=result.unwrap(); assert!(progress.fits(grant)); if written {output.push(byte[0]);} if job.ready() {break;}
    }
    assert!(job.ready()); assert_eq!(output.last(),Some(&b'}'));
    let value:serde_json::Value=serde_json::from_slice(&output).unwrap();
    let edges=value["edges"].as_array().unwrap(); assert_eq!(edges.len(),3);
    let poles:Vec<_>=edges.iter().filter(|e|e["kind"]=="collapsed").collect(); assert_eq!(poles.len(),2);
    for edge in poles {assert_eq!(edge["start"],edge["end"]); let curve=&value["curves3"][edge["curve"].as_u64().unwrap() as usize]; assert_eq!(curve["kind"],"line"); assert_eq!(curve["direction"],serde_json::json!([0.0,0.0,0.0]));}
}

#[test]
fn loop_and_face_rank_scans_reject_changed_revision() {
    for is_face in [false,true] {
        let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(2.0,3.0,4.0).unwrap();
        let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap();
        let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
        for _ in 0..100_000 {
            if if is_face {matches!(job.phase,Phase::FaceScan)} else {matches!(job.phase,Phase::LoopScan)} {break}
            let mut byte=[0];
            let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
            assert!(result.unwrap().1.fits(grant));
        }
        assert!(if is_face {matches!(job.phase,Phase::FaceScan)} else {matches!(job.phase,Phase::LoopScan)});
        let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
        assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
    }
}

#[test]
fn shell_and_solid_rank_scans_reject_changed_revision() {
    for is_solid in [false,true] {
        let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(2.0,3.0,4.0).unwrap();
        let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap();
        let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
        for _ in 0..100_000 {
            if if is_solid {matches!(job.phase,Phase::SolidScan)} else {matches!(job.phase,Phase::ShellScan)} {break}
            let mut byte=[0];
            let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
            assert!(result.unwrap().1.fits(grant));
        }
        assert!(if is_solid {matches!(job.phase,Phase::SolidScan)} else {matches!(job.phase,Phase::ShellScan)});
        let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
        assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
    }
}

#[test]
fn private_analytic_documents_pass_native_topology_admission_and_trim_geometry() {
    use semio_framework_3d_brep_representation::topology::solid_exchange::decode_json;
    for primitive in 0..5 {
        let mut kernel=Brep::new();
        let handle=match primitive {0=>kernel.box_prim_sync(2.0,3.0,4.0),1=>kernel.cylinder_prim_sync(2.0,3.0),2=>kernel.cone_prim_sync(2.0,3.0),3=>kernel.sphere_prim_sync(2.0),_=>kernel.torus_prim_sync(3.0,1.0)}.unwrap();
        let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap(); let mut output=Vec::new();
        let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
        for _ in 0..100_000 {
            let mut byte=[0];
            let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
            let (written,progress)=result.unwrap(); assert!(progress.fits(grant)); if written {output.push(byte[0]);} if job.ready() {break;}
        }
        assert!(job.ready()); assert_eq!(output.last(),Some(&b'}'));
        let exchange=decode_json(&output).unwrap(); let body=exchange.body();
        for (_,face) in body.faces.iter() {
            let surface=body.surfaces.get(face.surface).unwrap();
            for id in face.outer.iter().chain(face.inners.iter()) {
                let ring=body.loops.get(*id).unwrap(); let mut coedge=ring.first; let mut count=0;
                loop {
                    let use_=body.coedges.get(coedge).unwrap(); let edge=body.edges.get(use_.edge).unwrap();
                    let curve=body.curves3.get(edge.curve).unwrap(); let trim=body.curves2.get(use_.pcurve.unwrap()).unwrap();
                    for fraction in [0.0,0.5,1.0] {
                        let t=edge.range.0+(edge.range.1-edge.range.0)*fraction; let u=use_.prange.0+(use_.prange.1-use_.prange.0)*fraction;
                        let uv=trim.eval(u); let actual=surface.eval(uv.x,uv.y); let expected=curve.eval(t);
                        assert!(actual.distance(expected)<1e-8, "primitive {primitive}, error {}",actual.distance(expected));
                    }
                    count+=1; assert!(count<=4096); coedge=use_.next; if coedge==ring.first {break}
                }
            }
        }
        let mut bad:serde_json::Value=serde_json::from_slice(&output).unwrap(); bad["edges"][0]["curve"]=serde_json::json!(100000);
        assert!(decode_json(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
}

#[test]
fn global_label_gate_rejects_duplicate_and_unrepresentable_successor() {
    let cases:serde_json::Value=serde_json::from_str(include_str!("../🧪️tests/🧫️label-gate/🔣️.json")).unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for case in cases.as_array().unwrap() {
        let mut set=HistoryFoldSet::new(); let mut valid=true;
        for value in case["labels"].as_array().unwrap() {
            let label:u64=value.as_str().unwrap().parse().unwrap();
            if !label_pair_valid(label,label,true) || set.contains(&label) {valid=false;break}
            while set.next_insert_capacity_byte_demand(&label,grant.maximum_copy_bytes).unwrap()!=0 {
                assert!(set.reserve_insert_step(&label,grant).unwrap().fits(grant));
            }
            let (inserted,progress)=set.insert_reserved(label,grant).unwrap(); assert!(inserted && progress.fits(grant));
        }
        assert_eq!(valid,case["valid"].as_bool().unwrap());
    }

}

#[test]
fn global_label_gate_rejects_revision_change() {
    let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(2.0,3.0,4.0).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        if job.reach.reached() && matches!(job.phase,Phase::Labels) {break}
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        assert!(result.unwrap().1.fits(grant));
    }
    assert!(job.reach.reached() && matches!(job.phase,Phase::Labels));
    let _other=kernel.box_prim_sync(1.0,1.0,1.0).unwrap();
    assert!(job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).is_err());
}

#[test]
fn indexed_label_gate_waits_for_backing_capacity_without_emitting() {
    let mut kernel=Brep::new(); let handle=kernel.box_prim_sync(2.0,3.0,4.0).unwrap();
    let mut job=V2Vertices::plan(&kernel,handle.as_str()).unwrap();
    let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
    for _ in 0..100_000 {
        if job.reach.reached() && matches!(job.phase,Phase::Labels) {break}
        let mut byte=[0];
        let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),grant).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
        assert!(result.unwrap().1.fits(grant));
    }
    assert!(job.reach.reached() && matches!(job.phase,Phase::Labels));
    let quote=job.demand(&kernel,handle.as_str(),grant.maximum_copy_bytes).unwrap(); assert!(quote.capacity_bytes>0);
    let denied=RetainedCloneGrant {maximum_capacity_bytes:0,..grant}; let mut byte=[0];
    let (result,_)=OriginalRetirementPump::new().turn(1<<16,1<<20,||Some(1),denied).unwrap().with_effect(|effect|job.step(&kernel,handle.as_str(),&mut byte,effect)).unwrap().unwrap();
    let (written,progress)=result.unwrap(); assert!(!written); assert_eq!(progress.copied_items,0); assert_eq!(job.index,0); assert!(job.labels.is_empty());
}
