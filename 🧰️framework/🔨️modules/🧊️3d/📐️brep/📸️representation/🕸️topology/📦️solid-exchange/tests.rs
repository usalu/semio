use super::*;
use semio_framework_3d_brep_vector::{Pnt2, Vec2, Vec3, matrix::Frame3};
use serde_json::Value;

fn num(v: &Value) -> f64 { v.as_f64().unwrap() }
fn idx(v: &Value) -> usize { v.as_u64().unwrap() as usize }
fn seq(v: &Value) -> &[Value] { v.as_array().unwrap() }
fn pair(v: &Value) -> (f64,f64) { (num(&v[0]),num(&v[1])) }
fn p3(v: &Value) -> Pnt3 { Pnt3::new(num(&v[0]),num(&v[1]),num(&v[2])) }
fn v3(v: &Value) -> Vec3 { Vec3::new(num(&v[0]),num(&v[1]),num(&v[2])) }
fn label(v: &Value) -> PersistentLabel { PersistentLabel(v.as_str().unwrap().parse().unwrap()) }
fn cube() -> ExchangeTopology {
    let v: Value = serde_json::from_str(include_str!("../🧬️schema/solid-exchange/unit-cube.json")).unwrap();
    ExchangeTopology {
        vertices: seq(&v["vertices"]).iter().map(|x| Vertex { position:p3(&x["position"]),tol:Tol(num(&x["tolerance"])),label:label(&x["label"]) }).collect(),
        curves3: seq(&v["curves3"]).iter().map(|x| Curve3::Line { origin:p3(&x["origin"]),dir:v3(&x["direction"]) }).collect(),
        curves2: seq(&v["curves2"]).iter().map(|x| Curve2::Line { origin:Pnt2::new(num(&x["origin"][0]),num(&x["origin"][1])),dir:Vec2::new(num(&x["direction"][0]),num(&x["direction"][1])) }).collect(),
        surfaces: seq(&v["surfaces"]).iter().map(|x| {let f=&x["frame"]; Surface::Plane { frame:Frame3 { origin:p3(&f["origin"]),x:v3(&f["x"]),y:v3(&f["y"]),z:v3(&f["z"]) } }}).collect(),
        edges: seq(&v["edges"]).iter().map(|x| ExchangeEdge { collapsed:false,curve:idx(&x["curve"]),range:pair(&x["range"]),start:idx(&x["start"]),end:idx(&x["end"]),tol:Tol(num(&x["tolerance"])),label:label(&x["label"]) }).collect(),
        loops: seq(&v["loops"]).iter().map(|x| seq(&x["coedges"]).iter().map(|c| ExchangeCoedge { edge:idx(&c["edge"]),forward:c["forward"].as_bool().unwrap(),pcurve:idx(&c["pcurve"]),range:pair(&c["range"]) }).collect()).collect(),
        faces: seq(&v["faces"]).iter().map(|x| ExchangeFace { surface:idx(&x["surface"]),outer:idx(&x["outer"]),inners:seq(&x["inners"]).iter().map(idx).collect(),flipped:x["flipped"].as_bool().unwrap(),tol:Tol(num(&x["tolerance"])),label:label(&x["label"]) }).collect(),
        shells: seq(&v["shells"]).iter().map(|x| ExchangeShell { faces:seq(&x["faces"]).iter().map(idx).collect(),label:label(&x["label"]) }).collect(),
        solids: seq(&v["solids"]).iter().map(|x| ExchangeSolid { outer:idx(&x["outer"]),inners:seq(&x["inners"]).iter().map(idx).collect(),label:label(&x["label"]) }).collect(),
    }
}

#[test]
fn cube_materializes_without_losing_pcurves_or_identity() {
    let input=cube();
    let body=input.materialize().unwrap().body;
    assert_eq!(body.vertices.iter().count(),8); assert_eq!(body.edges.iter().count(),12);
    assert_eq!(body.curves3.iter().count(),12); assert_eq!(body.curves2.iter().count(),24);
    assert_eq!(body.faces.iter().count(),6); assert_eq!(body.shells.iter().count(),1); assert_eq!(body.solids.iter().count(),1);
    assert_eq!(body.labels.next(),29);
    for (i,(_, face)) in body.faces.iter().enumerate() {
        assert_eq!(face.label,input.faces[i].label);
        let coedges=body.loop_coedges(face.outer.unwrap()); assert_eq!(coedges.len(),4);
        for (j,id) in coedges.into_iter().enumerate() {
            let c=body.coedges.get(id).unwrap(); let expected=&input.loops[i][j];
            assert_eq!(c.forward,expected.forward); assert_eq!(c.prange,expected.range);
            assert_eq!(body.curves2.get(c.pcurve.unwrap()).unwrap(),&input.curves2[expected.pcurve]);
            assert_eq!(body.edges.get(c.edge).unwrap().label,input.edges[expected.edge].label);
        }
    }
}

#[test]
fn malformed_graph_is_rejected_without_panicking() {
    let mut invalid=cube(); invalid.loops[0][0].edge=usize::MAX; assert!(invalid.materialize().is_err());
    let mut invalid=cube(); invalid.edges[0].end=7; assert!(invalid.materialize().is_err());
    let mut invalid=cube(); invalid.faces[1].outer=0; assert!(invalid.materialize().is_err());
}

#[test]
fn shared_geometry_stays_shared() {
    let mut input=cube(); input.edges[1].curve=0; input.curves3.remove(1);
    for e in &mut input.edges {if e.curve>1 {e.curve-=1;}}
    input.loops[0][1].pcurve=0; input.curves2.remove(1);
    for ring in &mut input.loops {for c in ring {if c.pcurve>1 {c.pcurve-=1;}}}
    let body=input.materialize().unwrap().body;
    let edges:Vec<_>=body.edges.iter().map(|(_,e)|e).collect(); assert_eq!(edges[0].curve,edges[1].curve);
    let face=body.faces.iter().next().unwrap().1; let ring=body.loop_coedges(face.outer.unwrap());
    assert_eq!(body.coedges.get(ring[0]).unwrap().pcurve,body.coedges.get(ring[1]).unwrap().pcurve);
}

#[test]
fn rejects_open_or_misoriented_shells_and_label_overflow() {
    let mut invalid=cube(); invalid.shells[0].faces.pop(); assert_eq!(invalid.materialize().unwrap_err(),ExchangeError::Manifold);
    let mut invalid=cube(); invalid.loops[0].reverse(); for c in &mut invalid.loops[0] {c.forward=!c.forward;} assert_eq!(invalid.materialize().unwrap_err(),ExchangeError::Manifold);
    let mut invalid=cube(); invalid.solids[0].label=PersistentLabel(u64::MAX); assert_eq!(invalid.materialize().unwrap_err(),ExchangeError::Label);
}

#[test]
fn decodes_neutral_cube_bytes_and_rejects_malformed_documents() {
    let source=include_bytes!("../🧬️schema/solid-exchange/unit-cube.json");
    let body=decode_json(source).unwrap().body;
    assert_eq!(body.vertices.iter().count(),8); assert_eq!(body.curves2.iter().count(),24);
    assert_eq!(body.faces.iter().count(),6); assert_eq!(body.solids.iter().count(),1);
    let oracle:Value=serde_json::from_slice(source).unwrap();
    for (field,change) in [("version",serde_json::json!(1)),("extra",serde_json::json!(true))] {
        let mut bad=oracle.clone();bad[field]=change;assert!(decode_json(serde_json::to_string(&bad).unwrap().as_bytes()).is_err());
    }
    let mut bad=oracle.clone();bad["edges"][0]["start"]=serde_json::json!(999);assert!(decode_json(serde_json::to_string(&bad).unwrap().as_bytes()).is_err());
    let mut bad=oracle.clone();bad["curves3"][0]["kind"]=serde_json::json!("circle");assert!(decode_json(serde_json::to_string(&bad).unwrap().as_bytes()).is_err());
    assert_eq!(decode_json(&[0xff]).unwrap_err(),DecodeError::Json);
    assert_eq!(decode_json(&vec![b' ';262145]).unwrap_err(),DecodeError::Size);
    assert_eq!(decode_json_observing(source,&||true).unwrap_err(),DecodeError::Cancelled);
    assert!(decode_json(br#"{"format":"SEMIO_brep","format":"SEMIO_brep"}"#).is_err());
}

#[test]
fn decodes_cylinder_with_periodic_seam_and_exact_analytic_curves() {
    let source=include_bytes!("../🧬️schema/solid-exchange/unit-cylinder.json");
    let body=decode_json(source).unwrap().body;
    assert_eq!(body.vertices.iter().count(),2); assert_eq!(body.edges.iter().count(),3);
    assert_eq!(body.curves3.iter().count(),3); assert_eq!(body.curves2.iter().count(),5);
    assert_eq!(body.faces.iter().count(),3); assert_eq!(body.solids.iter().count(),1);
    let faces:Vec<_>=body.faces.iter().map(|(_,f)|f).collect();
    let lower=body.loop_coedges(faces[0].outer.unwrap()); let upper=body.loop_coedges(faces[1].outer.unwrap());
    let lower=body.coedges.get(lower[0]).unwrap(); let upper=body.coedges.get(upper[0]).unwrap();
    assert_eq!(lower.pcurve,upper.pcurve); assert!(matches!(body.curves2.get(lower.pcurve.unwrap()).unwrap(),Curve2::Circle{radius,..} if *radius==1.0));
    let edge=body.edges.get(lower.edge).unwrap(); assert_eq!(edge.v0,edge.v1); assert!(matches!(body.curves3.get(edge.curve).unwrap(),Curve3::Circle{radius,..} if *radius==1.0));
    let surface=body.surfaces.get(faces[2].surface).unwrap();
    assert!(matches!(surface,Surface::Cylinder{radius,..} if *radius==1.0));
    let ring=body.loop_coedges(faces[2].outer.unwrap()); assert_eq!(ring.len(),4);
    let first=body.coedges.get(ring[1]).unwrap(); let second=body.coedges.get(ring[3]).unwrap();
    assert_eq!(first.edge,second.edge); assert_ne!(first.forward,second.forward); assert_ne!(first.pcurve,second.pcurve);
    for t in [0.0,0.5,2.0] {let a=body.curves2.get(first.pcurve.unwrap()).unwrap().eval(t);let b=body.curves2.get(second.pcurve.unwrap()).unwrap().eval(t);let x=surface.eval(a.x,a.y);let y=surface.eval(b.x,b.y);assert!((x.x-y.x).abs()<1e-12 && (x.y-y.y).abs()<1e-12 && (x.z-y.z).abs()<1e-12);}
    let mut invalid:Value=serde_json::from_slice(source).unwrap();invalid["surfaces"][2]["radius"]=serde_json::json!(-1);
    assert!(decode_json(serde_json::to_string(&invalid).unwrap().as_bytes()).is_err());
}

#[test]
fn label_shift_boundaries_match_neutral_fixture() {
    let cases:Value=serde_json::from_str(include_str!("../🧬️schema/solid-exchange/label-shift-cases.json")).unwrap();
    for row in seq(&cases) {
        let parse=|v:&Value| v.as_str().unwrap().parse::<u64>().unwrap();
        let actual=checked_label_shift(parse(&row["target"]),parse(&row["sourceNext"]),seq(&row["labels"]).iter().map(parse));
        match row["error"].as_str() {Some("overflow")=>assert_eq!(actual,Err(LabelShiftError::Overflow)),Some("label")=>assert_eq!(actual,Err(LabelShiftError::InvalidLabel)),None=>assert_eq!(actual.unwrap().next,parse(&row["next"])),_=>panic!("unexpected oracle case")}
    }
}

#[test]
fn imported_label_plan_refuses_without_mutating_target() {
    let imported=cube().materialize().unwrap();
    let mut target=Body::new(); target.labels=LabelSource::from_next(u64::MAX);
    let original=target.clone();
    assert_eq!(imported.label_shift_plan(&target),Err(LabelShiftError::Overflow));
    assert_eq!(target,original);
}

#[test]
fn checked_import_merge_refuses_overflow_and_keeps_target_unchanged() {
    let imported=cube().materialize().unwrap();
    let mut target=Body::new(); target.labels=LabelSource::from_next(u64::MAX);
    let before=target.clone();
    assert!(matches!(imported.merge_into(&mut target),Err(LabelShiftError::Overflow)));
    assert_eq!(target,before);
    target.labels=LabelSource::from_next(7);
    let map=imported.merge_into(&mut target).unwrap();
    assert_eq!(map.solids.len(),1); assert_eq!(target.vertices.iter().count(),8); assert_eq!(target.labels.next(),36);
    let source=imported.body.solids.iter().next().unwrap().1.label.0;
    let result=target.solids.iter().next().unwrap().1.label.0;
    assert_eq!(result,source+7);
}

#[test]
fn recognizes_exact_box_and_rejects_hostile_geometry() {
    assert_eq!(cube().materialize().unwrap().recognized_axis_box(),Some([1.0,1.0,1.0]));
    let mut invalid=cube(); if let Curve3::Line{dir,..}=&mut invalid.curves3[0] {dir.x=0.25;} assert_eq!(invalid.materialize().unwrap().recognized_axis_box(),None);
    let mut invalid=cube(); if let Curve2::Line{dir,..}=&mut invalid.curves2[0] {dir.x+=1.0;} assert_eq!(invalid.materialize().unwrap().recognized_axis_box(),None);
    let mut invalid=cube(); if let Surface::Plane{frame}=&mut invalid.surfaces[0] {frame.z=-frame.z;} assert_eq!(invalid.materialize().unwrap().recognized_axis_box(),None);
    let mut invalid=cube(); invalid.faces[0].flipped=true; assert_eq!(invalid.materialize().unwrap().recognized_axis_box(),None);
    let mut invalid=cube(); invalid.vertices[1].position.x=0.5; assert_eq!(invalid.materialize().unwrap().recognized_axis_box(),None);
    assert_eq!(decode_json(include_bytes!("../🧬️schema/solid-exchange/unit-cylinder.json")).unwrap().recognized_axis_box(),None);
}

fn box_glb(mut doc:Value,payload:&[u8])->Vec<u8> {
    let total=36+payload.len(); doc["buffers"][0]["byteLength"]=serde_json::json!(total);if doc["bufferViews"][1]["byteLength"]==0 {doc["bufferViews"][1]["byteLength"]=serde_json::json!(payload.len());}
    let mut json=serde_json::to_vec(&doc).unwrap();while json.len()%4!=0 {json.push(b' ')}
    let mut bin=vec![0u8;36];bin.extend_from_slice(payload);while bin.len()%4!=0 {bin.push(0)}
    let length=12+8+json.len()+8+bin.len();let mut out=Vec::new();out.extend_from_slice(b"glTF");out.extend_from_slice(&2u32.to_le_bytes());out.extend_from_slice(&(length as u32).to_le_bytes());out.extend_from_slice(&(json.len() as u32).to_le_bytes());out.extend_from_slice(b"JSON");out.extend_from_slice(&json);out.extend_from_slice(&(bin.len() as u32).to_le_bytes());out.extend_from_slice(b"BIN\0");out.extend_from_slice(&bin);out
}

#[test]
fn exact_glb_admits_dedicated_topology_and_disjoint_source() {
    let cases:Value=serde_json::from_slice(include_bytes!("../🧬️schema/solid-exchange/glb-attachment-cases.json")).unwrap();
    let check=|name:&str,actual:bool| assert_eq!(actual,cases.as_array().unwrap().iter().find(|case|case["name"]==name).unwrap()["admitted"].as_bool().unwrap(),"{name}");
    let topology=include_bytes!("../🧬️schema/solid-exchange/unit-cube.json");
    let mut doc=box_glb_document();
    doc["extensions"]=serde_json::json!({"SEMIO_brep_topology":{"bufferView":1}});
    doc["extensionsUsed"]=serde_json::json!(["SEMIO_brep_topology"]);
    assert_eq!(decode_json(exact_box_glb_payload(&box_glb(doc.clone(),topology)).unwrap()).unwrap().recognized_axis_box(),Some([1.0,1.0,1.0]));
    check("topology-only",exact_box_glb_payload(&box_glb(doc.clone(),topology)).is_ok());
    let mut carrier=b"SBRP\x01\x01\x01\x02\x00\x01\x00\x00\x00idX".to_vec();
    let mut binary=topology.to_vec();binary.extend_from_slice(&carrier);
    doc["bufferViews"][1]["byteLength"]=serde_json::json!(topology.len());
    doc["bufferViews"].as_array_mut().unwrap().push(serde_json::json!({"buffer":0,"byteOffset":36+topology.len(),"byteLength":carrier.len()}));
    doc["extensions"]["SEMIO_brep"]=serde_json::json!({"bufferView":2});
    doc["extensionsUsed"]=serde_json::json!(["SEMIO_brep","SEMIO_brep_topology"]);
    assert_eq!(exact_box_glb_payload(&box_glb(doc.clone(),&binary)).unwrap(),topology);
    check("disjoint-source-carrier",exact_box_glb_payload(&box_glb(doc.clone(),&binary)).is_ok());
    assert!(matches!(unaccompanied_exact_glb_payload(&box_glb(doc.clone(), &binary)), Err(DecodeError::Unsupported)));
    for (field,value) in [("bufferView",serde_json::json!(1)),("extra",serde_json::json!(true))] {
        let mut bad=doc.clone();bad["extensions"]["SEMIO_brep"][field]=value;assert!(exact_box_glb_payload(&box_glb(bad,&binary)).is_err());
    }
    let mut bad=doc.clone();bad["extensions"]["SEMIO_brep"]["bufferView"]=serde_json::json!(1);check("same-view",exact_box_glb_payload(&box_glb(bad,&binary)).is_ok());
    let mut bad=doc.clone();bad["bufferViews"][2]["byteOffset"]=serde_json::json!(36+topology.len()-1);check("overlapping-ranges",exact_box_glb_payload(&box_glb(bad,&binary)).is_ok());
    let mut bad=doc.clone();bad["extensionsUsed"]=serde_json::json!(["SEMIO_brep_topology","SEMIO_brep_topology"]);check("duplicate-declaration",exact_box_glb_payload(&box_glb(bad,&binary)).is_ok());
    let mut bad=doc.clone();bad["bufferViews"][1]["extensions"]=serde_json::json!({"EXT_meshopt_compression":{}});check("compressed-view",exact_box_glb_payload(&box_glb(bad,&binary)).is_ok());
    carrier[0]=b'X';binary.truncate(topology.len());binary.extend_from_slice(&carrier);check("invalid-source-signature",exact_box_glb_payload(&box_glb(doc.clone(),&binary)).is_ok());
    carrier[0]=b'S';carrier[9]=2;binary.truncate(topology.len());binary.extend_from_slice(&carrier);check("invalid-source-extent",exact_box_glb_payload(&box_glb(doc,&binary)).is_ok());
}
fn box_glb_document()->Value {serde_json::json!({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[0,0,0]}],"buffers":[{"byteLength":0}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":0}],"extensionsUsed":["SEMIO_brep"],"extensions":{"SEMIO_brep":{"bufferView":1}}})}
#[test]
fn exact_box_glb_rejects_transforms_roots_versions_and_invalid_extents() {
    let payload=include_bytes!("../🧬️schema/solid-exchange/unit-cube.json"); let doc=box_glb_document(); let glb=box_glb(doc.clone(),payload);
    assert_eq!(decode_json(exact_box_glb_payload(&glb).unwrap()).unwrap().recognized_axis_box(),Some([1.0,1.0,1.0]));
    for (field,value) in [("translation",serde_json::json!([1,0,0])),("matrix",serde_json::json!([1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1])),("children",serde_json::json!([]))] {
        let mut bad=doc.clone();bad["nodes"][0][field]=value;assert!(exact_box_glb_payload(&box_glb(bad,payload)).is_err());
    }
    let mut bad=doc.clone();bad["scenes"][0]["nodes"]=serde_json::json!([0,0]);assert!(exact_box_glb_payload(&box_glb(bad,payload)).is_err());
    let mut bad=doc.clone();bad["nodes"][0]["extensions"]=serde_json::json!({"EXT_mesh_gpu_instancing":{}});assert!(exact_box_glb_payload(&box_glb(bad,payload)).is_err());
    let mut bad=doc.clone();bad["buffers"][0]["uri"]=serde_json::json!("external.bin");assert!(exact_box_glb_payload(&box_glb(bad,payload)).is_err());
    let mut bad=doc.clone();bad["animations"]=serde_json::json!([]);assert!(exact_box_glb_payload(&box_glb(bad,payload)).is_err());
    let mut bad=doc.clone();bad["scenes"].as_array_mut().unwrap().push(serde_json::json!({"nodes":[0]}));assert!(exact_box_glb_payload(&box_glb(bad,payload)).is_err());
    let mut version:Value=serde_json::from_slice(payload).unwrap();version["version"]=serde_json::json!(1);let wrong=box_glb(doc.clone(),version.to_string().as_bytes());assert!(decode_json(exact_box_glb_payload(&wrong).unwrap()).is_err());
    assert!(exact_box_glb_payload(&glb[..glb.len()-1]).is_err());assert!(exact_box_glb_payload(&vec![0;1024*1024+1]).is_err());
}


#[test]
fn decodes_sphere_and_rejects_malformed_poles() {
    let source=include_bytes!("../🧬️schema/solid-exchange/unit-sphere.json");
    let body=decode_json(source).unwrap().body;
    assert_eq!(body.vertices.iter().count(),2); assert_eq!(body.edges.iter().count(),3);
    let face=body.faces.iter().next().unwrap().1;
    assert!(matches!(body.surfaces.get(face.surface),Some(Surface::Sphere{radius,..}) if *radius==1.0));
    let ring=body.loop_coedges(face.outer.unwrap()); assert_eq!(ring.len(),4);
    let coedges:Vec<_>=ring.iter().map(|id|body.coedges.get(*id).unwrap()).collect();
    assert_eq!(coedges[1].edge,coedges[3].edge); assert_ne!(coedges[1].forward,coedges[3].forward);
    for (i,id) in ring.iter().enumerate() {
        let c=body.coedges.get(*id).unwrap();
        let expected:Value=serde_json::from_slice(source).unwrap();
        assert_eq!(c.prange,pair(&expected["loops"][0]["coedges"][i]["range"]));
        assert_eq!(body.edges.get(c.edge).unwrap().label,label(&expected["edges"][idx(&expected["loops"][0]["coedges"][i]["edge"])]["label"]));
    }
    let base:Value=serde_json::from_slice(source).unwrap();
    let mut cases=Vec::new();
    let mut bad=base.clone();bad["loops"][0]["coedges"][3]["forward"]=serde_json::json!(true);cases.push(bad);
    let mut bad=base.clone();bad["curves2"][0]["origin"]=serde_json::json!([0,0]);cases.push(bad);
    let mut bad=base.clone();bad["loops"][0]["coedges"][0]["range"]=serde_json::json!([0,3]);cases.push(bad);
    let mut bad=base.clone();bad["curves3"][0]["radius"]=serde_json::json!(2);cases.push(bad);
    let mut bad=base.clone();bad["surfaces"][0]["frame"]["z"]=serde_json::json!([0,0,-1]);cases.push(bad);
    let mut bad=base.clone();bad["edges"][1]["end"]=serde_json::json!(1);cases.push(bad);
    for bad in cases {assert!(decode_json(bad.to_string().as_bytes()).is_err())}
    for (path,value) in [(["edges","1","kind"],serde_json::json!("ordinary")),(["curves3","1","direction"],serde_json::json!([1,0,0])),(["vertices","0","position"],serde_json::json!([0,0,0]))] {
        let mut bad=base.clone(); bad[path[0]][path[1].parse::<usize>().unwrap()][path[2]]=value;
        assert!(decode_json(bad.to_string().as_bytes()).is_err());
    }
}

#[test]
fn decodes_neutral_cone_and_torus() {
    for (source,cone) in [(include_bytes!("../🧬️schema/solid-exchange/unit-cone.json").as_slice(),true),(include_bytes!("../🧬️schema/solid-exchange/unit-torus.json").as_slice(),false)] {
        let body=decode_json(source).unwrap().body;
        let surfaces:Vec<_>=body.surfaces.iter().map(|(_,s)|s).collect();
        if cone {assert!(matches!(surfaces[0],Surface::Cone{half_angle,..} if (*half_angle-0.5_f64.atan()).abs()<1e-12)); assert_eq!(body.faces.iter().count(),2);}
        else {assert!(matches!(surfaces[0],Surface::Torus{major_radius,minor_radius,..} if *major_radius==2.0 && *minor_radius==0.5)); assert_eq!(body.faces.iter().count(),1);}
        assert_eq!(body.edges.iter().count(),2); assert_eq!(body.solids.iter().count(),1);
        let mut bad:Value=serde_json::from_slice(source).unwrap();
        for (i,(_,face)) in body.faces.iter().enumerate() {
            let loop_index=idx(&bad["faces"][i]["outer"]);
            for (j,id) in body.loop_coedges(face.outer.unwrap()).iter().enumerate() {
                let c=body.coedges.get(*id).unwrap(); let expected=&bad["loops"][loop_index]["coedges"][j];
                assert_eq!(c.forward,expected["forward"].as_bool().unwrap()); assert_eq!(c.prange,pair(&expected["range"]));
                assert_eq!(body.edges.get(c.edge).unwrap().label,label(&bad["edges"][idx(&expected["edge"])]["label"]));
            }
        }
        if cone {bad["surfaces"][0]["halfAngle"]=serde_json::json!(std::f64::consts::FRAC_PI_2);}
        else {bad["surfaces"][0]["minorRadius"]=serde_json::json!(2);}
        assert!(decode_json(bad.to_string().as_bytes()).is_err());
    }
}

#[test]
fn recognizes_only_complete_canonical_sphere() {
    let source=include_bytes!("../🧬️schema/solid-exchange/unit-sphere.json");
    assert_eq!(decode_json(source).unwrap().recognized_origin_sphere(),Some(1.0));
    let original:Value=serde_json::from_slice(source).unwrap();
    let mut small=original.clone();
    small["surfaces"][0]["radius"]=serde_json::json!(0.1); small["curves3"][0]["radius"]=serde_json::json!(0.1);
    for (i,z) in [(0,-0.1),(1,0.1)] {small["vertices"][i]["position"][2]=serde_json::json!(z); small["curves3"][i+1]["origin"][2]=serde_json::json!(z);}
    assert_eq!(decode_json(serde_json::to_string(&small).unwrap().as_bytes()).unwrap().recognized_origin_sphere(),Some(0.1));
    let mut native_tolerance=original.clone();
    for field in ["vertices","edges","faces"] {for item in native_tolerance[field].as_array_mut().unwrap() {item["tolerance"]=serde_json::json!(Tol::DEFAULT.value());}}
    assert_eq!(decode_json(native_tolerance.to_string().as_bytes()).unwrap().recognized_origin_sphere(),Some(1.0));
    for field in ["vertices","edges","faces"] {
        let mut bad=native_tolerance.clone(); bad[field][0]["tolerance"]=serde_json::json!(Tol::DEFAULT.value()*2.0);
        assert!(decode_json(bad.to_string().as_bytes()).map_or(true,|body|body.recognized_origin_sphere().is_none()));
    }
    let mut huge=original.clone();
    huge["surfaces"][0]["radius"]=serde_json::json!(1e155); huge["curves3"][0]["radius"]=serde_json::json!(1e155);
    for (i,z) in [(0,-1e155),(1,1e155)] {huge["vertices"][i]["position"][2]=serde_json::json!(z); huge["curves3"][i+1]["origin"][2]=serde_json::json!(z);}
    assert!(decode_json(huge.to_string().as_bytes()).map_or(true,|body|body.recognized_origin_sphere().is_none()));
    for (field,index,key,value) in [
        ("surfaces",0,"radius",serde_json::json!(1.00000000001)),
        ("faces",0,"flipped",serde_json::json!(true)),
        ("vertices",0,"tolerance",serde_json::json!(0.001)),
    ] {
        let mut bad=original.clone(); bad[field][index][key]=value;
        assert!(decode_json(serde_json::to_string(&bad).unwrap().as_bytes()).map_or(true,|body|body.recognized_origin_sphere().is_none()));
    }
}

#[test]
fn recognizes_only_complete_canonical_cylinder() {
    let source=include_bytes!("../🧬️schema/solid-exchange/unit-cylinder.json");
    assert_eq!(decode_json(source).unwrap().recognized_origin_cylinder(),Some((1.0,2.0)));
    let original:Value=serde_json::from_slice(source).unwrap();
    for (field,index,key,value) in [
        ("surfaces",2,"radius",serde_json::json!(1.1)),
        ("faces",0,"flipped",serde_json::json!(true)),
        ("vertices",0,"tolerance",serde_json::json!(0.001)),
        ("curves2",2,"origin",serde_json::json!([0,0])),
        ("curves2",0,"radius",serde_json::json!(0.5)),
        ("curves3",2,"direction",serde_json::json!([0,0,2])),
        ("edges",1,"range",serde_json::json!([0,3])),
    ] {
        let mut bad=original.clone(); bad[field][index][key]=value;
        assert!(decode_json(bad.to_string().as_bytes()).map_or(true,|body|body.recognized_origin_cylinder().is_none()));
    }
    let mut altered=original.clone();
    altered["loops"][0]["coedges"][0]["range"]=serde_json::json!([0,6.283185307179586]);
    assert!(decode_json(altered.to_string().as_bytes()).map_or(true,|body|body.recognized_origin_cylinder().is_none()));
    let mut altered=original.clone(); altered["shells"][0]["faces"]=serde_json::json!([0,1]);
    assert!(decode_json(altered.to_string().as_bytes()).is_err());
    let mut altered=original.clone(); altered["curves2"].as_array_mut().unwrap().push(serde_json::json!({"kind":"circle","center":[0,0],"radius":1}));
    assert!(decode_json(altered.to_string().as_bytes()).is_err());
    let mut native_tolerance=original.clone();
    for field in ["vertices","edges","faces"] {for item in native_tolerance[field].as_array_mut().unwrap() {item["tolerance"]=serde_json::json!(1e-7);}}
    assert_eq!(decode_json(native_tolerance.to_string().as_bytes()).unwrap().recognized_origin_cylinder(),Some((1.0,2.0)));
    let mut narrow=original.clone();
    narrow["vertices"][1]["position"][2]=serde_json::json!(2e-7); narrow["curves3"][1]["frame"]["origin"][2]=serde_json::json!(2e-7);
    narrow["surfaces"][1]["frame"]["origin"][2]=serde_json::json!(2e-7); narrow["edges"][2]["range"][1]=serde_json::json!(2e-7);
    narrow["curves2"][3]["origin"][1]=serde_json::json!(2e-7);
    for i in [1,3] {narrow["loops"][2]["coedges"][i]["range"][1]=serde_json::json!(2e-7);}
    assert!(decode_json(narrow.to_string().as_bytes()).unwrap().recognized_origin_cylinder().is_none());
    let mut native=original.clone();
    native["edges"][2]["range"]=serde_json::json!([0,1]); native["curves3"][2]["direction"]=serde_json::json!([0,0,2]);
    for i in [1,3] {native["loops"][2]["coedges"][i]["range"]=serde_json::json!([0,1]);}
    for i in [2,4] {native["curves2"][i]["direction"]=serde_json::json!([0,2]);}
    assert_eq!(decode_json(native.to_string().as_bytes()).unwrap().recognized_origin_cylinder(),Some((1.0,2.0)));
    native["curves2"][4]["direction"]=serde_json::json!([0,1]);
    assert!(decode_json(native.to_string().as_bytes()).unwrap().recognized_origin_cylinder().is_none());
    let mut huge=original.clone();
    for i in 0..2 {huge["vertices"][i]["position"][0]=serde_json::json!(1e155); huge["curves3"][i]["radius"]=serde_json::json!(1e155);}
    huge["curves3"][2]["origin"][0]=serde_json::json!(1e155); huge["curves2"][0]["radius"]=serde_json::json!(1e155); huge["surfaces"][2]["radius"]=serde_json::json!(1e155);
    assert!(decode_json(huge.to_string().as_bytes()).unwrap().recognized_origin_cylinder().is_none());
    let mut permuted=original.clone();
    for field in ["vertices","curves3","curves2","surfaces","edges","loops","faces"] {permuted[field].as_array_mut().unwrap().reverse();}
    let remap=|value:&mut Value,len:usize| *value=serde_json::json!(len-1-value.as_u64().unwrap() as usize);
    for e in permuted["edges"].as_array_mut().unwrap() {remap(&mut e["curve"],3); remap(&mut e["start"],2); remap(&mut e["end"],2);}
    for ring in permuted["loops"].as_array_mut().unwrap() {for c in ring["coedges"].as_array_mut().unwrap() {remap(&mut c["edge"],3); remap(&mut c["pcurve"],5);}}
    for face in permuted["faces"].as_array_mut().unwrap() {remap(&mut face["surface"],3); remap(&mut face["outer"],3);}
    for face in permuted["shells"][0]["faces"].as_array_mut().unwrap() {remap(face,3);}
    for field in ["vertices","edges","faces","shells","solids"] {for item in permuted[field].as_array_mut().unwrap() {let n=item["label"].as_str().unwrap().parse::<u64>().unwrap()+100; item["label"]=serde_json::json!(n.to_string());}}
    assert_eq!(decode_json(permuted.to_string().as_bytes()).unwrap().recognized_origin_cylinder(),Some((1.0,2.0)));
    let mut reordered=original.clone(); reordered["shells"][0]["faces"]=serde_json::json!([2,0,1]);
    reordered["loops"][2]["coedges"].as_array_mut().unwrap().rotate_left(2);
    assert_eq!(decode_json(reordered.to_string().as_bytes()).unwrap().recognized_origin_cylinder(),Some((1.0,2.0)));
}

#[test]
fn bore_face_roles_match_neutral_fixture() {
    use crate::contract::{BoreFaceRole,BorePreviewSource};
    let rows:Value=serde_json::from_str(include_str!("../🧬️schema/solid-exchange/bore-face-role-cases.json")).unwrap();
    for row in seq(&rows) {
        let source=BorePreviewSource{origin:[0.0,0.0,0.0],dimensions:[3.0,3.0,2.0],center:[1.5,1.5],radius:0.5,bore_span:[num(&row["span"][0]),num(&row["span"][1])],first_label:100,volume:0.0};
        for (i,role) in seq(&row["roles"]).iter().enumerate() {
            let expected=match role.as_str().unwrap() {"stock"=>BoreFaceRole::Stock,"cutter"=>BoreFaceRole::Cutter,_=>panic!("unknown face role")};
            assert_eq!(source.face_role(i),Some(expected));
        }
        assert_eq!(source.face_role(seq(&row["roles"]).len()),None);
        assert_eq!(source.face_role(usize::MAX),None);
    }
}
