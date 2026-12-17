//! 🌳️ Regression laws for self-intersection candidate enumeration.

use super::*;
use semio_framework_3d_brep_queries::bounding_volume::spatial::Bvh;
use semio_framework_3d_brep_construction::{euler::{add_shell,add_solid},primitives::{make_box,make_planar_face_from_points}};
use semio_framework_3d_brep_representation::topology::history::OpRecorder;

/// 🧪️ Confirms the indexed candidates agree with independent overlap cases, including exact touches.
#[test]
fn bvh_candidates_match_neutral_fixture_and_exhaustive_scan() {
    let f: serde_json::Value=serde_json::from_str(include_str!("../🧫️cases/self-intersection-broadphase.json")).unwrap();
    let entries=f["boxes"].as_array().unwrap();
    let bounds: Vec<Option<Aabb>>=entries.iter().map(|b| Some(Aabb { min:serde_json::from_value(b["min"].clone()).unwrap(),max:serde_json::from_value(b["max"].clone()).unwrap() })).collect();
    let tree=Bvh::build(bounds.iter().enumerate().filter_map(|(i,b)|b.clone().map(|b|(b,i))).collect());
    let actual: Vec<[String;2]>=bounds.iter().enumerate().flat_map(|(i,_)| overlap_candidates(&tree,&bounds,&[],i).into_iter().map(move |j| [entries[i]["id"].as_str().unwrap().to_string(),entries[j]["id"].as_str().unwrap().to_string()])).collect();
    let expected: Vec<[String;2]>=serde_json::from_value(f["expectedPairs"].clone()).unwrap();
    assert_eq!(actual,expected);
    let mut seed=0x5eed_u64;
    let mut many=Vec::new();
    for _ in 0..256 {
        let mut next=|| {seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);((seed>>32) as i32 as f64)/2147483648.0};
        let min=[next(),next(),next()];let extent=[next().abs(),next().abs(),next().abs()];
        many.push(Some(Aabb{min,max:std::array::from_fn(|i|min[i]+extent[i])}));
    }
    let tree=Bvh::build(many.iter().enumerate().map(|(i,b)|(b.clone().unwrap(),i)).collect());
    for i in 0..many.len() {
        let expected:Vec<_>=(i+1..many.len()).filter(|&j|aabb_overlaps(many[i].as_ref().unwrap(),many[j].as_ref().unwrap())).collect();
        assert_eq!(overlap_candidates(&tree,&many,&[],i),expected);
    }
    let mut partial=many.clone();partial[3]=None;
    let tree=Bvh::build(partial.iter().enumerate().filter_map(|(i,b)|b.clone().map(|b|(b,i))).collect());
    for i in 0..partial.len() {let actual=overlap_candidates(&tree,&partial,&[3],i);if i<3 {assert!(actual.contains(&3));}if i==3 {assert_eq!(actual,(4..partial.len()).collect::<Vec<_>>());}}
}

/// 📈️ Prunes every pair in a large separated layout without changing inclusive overlap semantics.
#[test]
fn bvh_prunes_separated_face_bounds() {
    let bounds: Vec<Option<Aabb>>=(0..10_000).map(|i| {let x=i as f64 * 2.0;Some(Aabb {min:[x,0.0,0.0],max:[x+1.0,1.0,1.0]})}).collect();
    let tree=Bvh::build(bounds.iter().enumerate().map(|(i,b)|(b.clone().unwrap(),i)).collect());
    assert!((0..bounds.len()).all(|i|overlap_candidates(&tree,&bounds,&[],i).is_empty()));
}

/// 🧪️ Preserves the ordered narrow-phase findings for intersecting triangles and analytic faces.
#[test]
fn accelerated_probe_matches_original_findings() {
    let mut body=Body::new();let mut rec=OpRecorder::new();
    make_box(&mut body,2.0,2.0,2.0,&mut rec).unwrap();
    let points=[
        [Pnt3::new(0.0,0.0,0.0),Pnt3::new(2.0,0.0,0.0),Pnt3::new(0.0,2.0,0.0)],
        [Pnt3::new(0.5,-0.5,-1.0),Pnt3::new(0.5,1.5,-1.0),Pnt3::new(0.5,0.5,1.0)],
        [Pnt3::new(8.0,8.0,0.0),Pnt3::new(9.0,8.0,0.0),Pnt3::new(8.0,9.0,0.0)],
    ];
    let faces=points.iter().map(|p|make_planar_face_from_points(&mut body,p,&mut rec).unwrap()).collect();
    let shell=add_shell(&mut body,faces,&mut rec);add_solid(&mut body,shell,vec![],&mut rec);
    let mut expected=Vec::new();let mut actual=Vec::new();
    check_self_intersection_probe_brute(&body,&mut expected);
    check_self_intersection_probe(&body,&mut actual);
    assert!(expected.iter().any(|issue|issue.code=="face-self-intersection"));
    assert_eq!(actual,expected);
}

/// 🧪️ Preserves every existing triangle crossing and touch decision after candidate pruning.
#[test]
fn accelerated_probe_preserves_triangle_neutral_contract() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/triangular-intersection.json")).unwrap();
    let points=|row:&serde_json::Value|{
        let values:[[f64;3];3]=serde_json::from_value(row.clone()).unwrap();
        values.map(|[x,y,z]|Pnt3::new(x,y,z))
    };
    for case in fixture["cases"].as_array().unwrap() {
        let mut body=Body::new();let mut rec=OpRecorder::new();
        let first=make_planar_face_from_points(&mut body,&points(&fixture["triangle"]),&mut rec).unwrap();
        let second=make_planar_face_from_points(&mut body,&points(&case["triangle"]),&mut rec).unwrap();
        let shell=add_shell(&mut body,vec![first,second],&mut rec);add_solid(&mut body,shell,vec![],&mut rec);
        let mut expected=Vec::new();let mut actual=Vec::new();
        check_self_intersection_probe_brute(&body,&mut expected);
        check_self_intersection_probe(&body,&mut actual);
        assert_eq!(actual,expected,"{}",case["id"]);
        assert_eq!(actual.iter().any(|issue|issue.code=="face-self-intersection"),case["intersects"].as_bool().unwrap(),"{}",case["id"]);
    }
}
