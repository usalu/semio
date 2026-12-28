use super::*;
use super::super::graph::{GeometryConstituent,GeometryEntity,GeometryGraph,GeometryStandard};
use semio_s_artifact_stdio_contract::part21::{Part21Document,Part21Value,parse_part21};
struct Graph(Part21Document);
impl GeometryGraph for Graph {
 type Value=Part21Value;
 fn standard(&self)->GeometryStandard{GeometryStandard::Ifc4}
 fn len(&self)->usize{self.0.instances.len()}
 fn source_identity(&self)->usize{self as *const _ as usize}
 fn entity(&self,index:usize)->Option<GeometryEntity<'_,Self::Value>>{let row=self.0.instances.get(index)?;let (name,args)=row.entities.first()?;Some(GeometryEntity{id:row.id,name,args,constituent_count:row.entities.len()})}
 fn constituent(&self,instance:usize,index:usize)->Option<GeometryConstituent<'_,Self::Value>>{let (name,args)=self.0.instances.get(instance)?.entities.get(index)?;Some(GeometryConstituent{name,args})}
}
fn index(graph: &Graph) -> (std::collections::HashMap<u64, GeometryEntity<'_, Part21Value>>, DirectStyleIndex) {
    let mut entities = std::collections::HashMap::new();
    let mut styles = DirectStyleIndex::new();
    for i in 0..graph.len() {
        let row = graph.entity(i).unwrap();
        assert!(entities.insert(row.id, row).is_none());
        styles.observe(row);
    }
    (entities, styles)
}

#[test]
fn direct_surface_style_matches_independent_rgba_vectors() {
    let graph = Graph(parse_part21(include_str!("🧪️tests/styled-ifc4x3.ifc")).unwrap());
    let (entities, styles) = index(&graph);
    assert!(!styles.is_empty());
    let cases = semio_framework_pack_json::parse(include_str!("🧪️tests/styled-ifc4x3.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in cases["groups"].as_array().unwrap() {
        let expected = std::array::from_fn(|i| row["rgba"][i].as_f64().unwrap());
        let selected = styles.lookup(row["item"].as_u64().unwrap());
        assert!(selected.is_present());
        let mut work = 0;
        let mut lookup = |id| { work += 1; entities.get(&id).copied().ok_or_else(|| "missing".to_string()) };
        assert_eq!(resolve_direct(selected, graph.standard(), &mut lookup).unwrap(), Some(expected));
        assert!(work <= 4, "resolution must not scan the graph");
    }
    let missing = styles.lookup(12);
    assert!(!missing.is_present());
    assert_eq!(resolve_direct(missing, graph.standard(), &mut |_| Err("unexpected lookup".into())).unwrap(), None);
    let mut calls = 0;
    let mut canceled = |_id| { calls += 1; Err("cancelled".into()) };
    assert_eq!(resolve_direct::<Part21Value>(styles.lookup(13), graph.standard(), &mut canceled).unwrap_err(), "cancelled");
    assert_eq!(calls, 1);
}

#[test]
fn duplicate_direct_styles_are_refused() {
    let mut doc = parse_part21(include_str!("🧪️tests/styled-ifc4x3.ifc")).unwrap();
    let mut duplicate = doc.instances.iter().find(|row| row.id == 23).unwrap().clone();
    duplicate.id = 28;
    doc.instances.push(duplicate);
    let graph = Graph(doc);
    let (_, styles) = index(&graph);
    assert!(styles.lookup(13).is_present());
    assert_eq!(resolve_direct::<Part21Value>(styles.lookup(13), graph.standard(), &mut |_| Err("unexpected lookup".into())).unwrap_err(), "style-ambiguous-item");
}

#[test]
fn mixed_style_projection_preserves_product_interaction_and_materials() {
    let graph = Graph(parse_part21(include_str!("🧪️tests/styled-ifc4x3.ifc")).unwrap());
    let scene = super::super::project(&graph);
    assert_eq!(scene.meshes.len(), 2);
    let cases = semio_framework_pack_json::parse(include_str!("🧪️tests/styled-ifc4x3.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in cases["groups"].as_array().unwrap() {
        let item = row["item"].as_u64().unwrap();
        let expected: [f64; 4] = std::array::from_fn(|i| row["rgba"][i].as_f64().unwrap());
        let mesh = scene.meshes.iter().find(|mesh| mesh.style.as_ref().is_some_and(|style| style.item == item)).unwrap();
        assert_eq!(mesh.style.as_ref().unwrap().rgba, expected);
        assert_eq!(mesh.triangles.len(), row["triangles"].as_u64().unwrap() as usize);
    }
    let payload = scene.into_presentation();
    let instances = semio_framework_pack_json::parse(&payload.instances_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for (id, color, opacity) in [("ifc-16-14-item-13", "#bf4020", 0.75), ("ifc-16-14-item-19", "#2040bf", 1.)] {
        let row = instances.as_array().unwrap().iter().find(|row| row["id"].as_str() == Some(id)).unwrap();
        assert_eq!(row["interactionId"].as_str(), Some("ifc-16"));
        assert_eq!(row["color"].as_str(), Some(color));
        assert_eq!(row["opacity"].as_f64(), Some(opacity));
    }
}
