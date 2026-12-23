//! 📇️ Registration of the mesh schema and every polygon operator in the flow registry.

use semio_s_spatial_kernel_semio_session::*;
use semio_os_flow_mesh::*;
use neural_engine::ChannelSpec;
use neural_engine::Dictionary;
use neural_engine::Registry;
use neural_engine::Value;
use neural_engine::FieldSpec;
use neural_engine::Schema;
use semio_framework_value::ValueType;
use super::{MeshOperation, analyze, describe, positive, selection, vector};

/// 🥽️ Declares the representation fidelity of each owned polygon operator.
pub fn operation_quality(operation: &str) -> &'static str {
    match operation { "fromBrep" => "TessellatedMesh", "toBrep" => "MeshDerivedBRep", _ => "PolygonMesh" }
}

pub fn register_mesh(registry: &mut Registry, session: &Session) {
    registry.register_schema(Schema { id: "mesh".into(), module: "brep".into(), name: "Polygon Mesh".into(), icon: "emoji:🥽️".into(), summary: "Indexed polygon vertices and faces".into(), fields: vec![FieldSpec::new("data", ValueType::Text), FieldSpec::new("preview", ValueType::Text)] });
    let definitions: &[(&str, &str, &[(&str, f64)])] = &[
        ("construct", "Mesh Creation", &[]),
        ("box", "Mesh Creation", &[("width", 1.0), ("height", 1.0), ("depth", 1.0)]),
        ("plane", "Mesh Creation", &[("width", 1.0), ("depth", 1.0)]),
        ("torus", "Mesh Creation", &[("major", 2.0), ("minor", 0.5), ("segments", 32.0), ("rings", 16.0)]),
        ("uvSphere", "Mesh Creation", &[("radius", 1.0), ("segments", 32.0), ("rings", 16.0)]),
        ("sphere", "Mesh Creation", &[("radius", 1.0), ("subdivisions", 2.0)]),
        ("cylinder", "Mesh Creation", &[("radius", 1.0), ("height", 1.0), ("segments", 32.0)]),
        ("cone", "Mesh Creation", &[("radius", 1.0), ("height", 1.0), ("segments", 32.0)]),
        ("fromBrep", "Mesh Conversion", &[("deflection", 0.1)]),
        ("toBrep", "Mesh Conversion", &[("tolerance", 0.001)]),
        ("translate", "Mesh Editing", &[]),
        ("transform", "Mesh Editing", &[]),
        ("rotate", "Mesh Editing", &[("angle", 0.0)]),
        ("scale", "Mesh Editing", &[]),
        ("moveVertices", "Mesh Editing", &[]),
        ("translateComponents", "Mesh Editing", &[]),
        ("rotateComponents", "Mesh Editing", &[("angle", 0.0)]),
        ("scaleComponents", "Mesh Editing", &[]),
        ("bevel", "Mesh Editing", &[("amount", 0.1), ("segments", 1.0)]),
        ("dissolveEdges", "Mesh Editing", &[]),
        ("bridge", "Mesh Editing", &[]),
        ("extrudeBoundary", "Mesh Editing", &[]),
        ("dissolveVertices", "Mesh Editing", &[]),
        ("mergeVertices", "Mesh Editing", &[("tolerance", 0.0001)]),
        ("moveProportional", "Mesh Editing", &[("radius", 1.0)]),
        ("snapVertices", "Mesh Editing", &[("grid", 1.0)]),
        ("mirror", "Mesh Editing", &[("tolerance", 0.0001)]),
        ("decimate", "Mesh Editing", &[("ratio", 0.5)]),
        ("combine", "Mesh Editing", &[]),
        ("intersect", "Mesh Editing", &[]),
        ("difference", "Mesh Editing", &[]),
        ("union", "Mesh Editing", &[]),
        ("mergeCoplanar", "Mesh Repair", &[]),
        ("loopCut", "Mesh Editing", &[("cuts", 1.0)]),
        ("knifeCut", "Mesh Editing", &[("face", 0.0)]),
        ("extrude", "Mesh Editing", &[("distance", 1.0)]),
        ("inset", "Mesh Editing", &[("amount", 0.1)]),
        ("subdivide", "Mesh Editing", &[]),
        ("flip", "Mesh Editing", &[]),
        ("deleteFaces", "Mesh Editing", &[]),
        ("triangulate", "Mesh Editing", &[]),
        ("weld", "Mesh Repair", &[("tolerance", 0.0001)]),
        ("orient", "Mesh Repair", &[]),
        ("fillHoles", "Mesh Repair", &[]),
        ("setShading", "Mesh Surface", &[]),
        ("recomputeNormals", "Mesh Surface", &[]),
        ("markSeams", "Mesh Surface", &[]),
        ("unwrapUv", "Mesh Surface", &[]),
        ("inspectVertex", "Mesh Analysis", &[("index", 0.0)]),
        ("inspectEdge", "Mesh Analysis", &[("index", 0.0)]),
        ("inspectFace", "Mesh Analysis", &[("index", 0.0)]),
        ("analyze", "Mesh Analysis", &[]),
        ("importObj", "Mesh Interchange", &[]),
        ("importStl", "Mesh Interchange", &[]),
        ("importGlb", "Mesh Interchange", &[]),
        ("exportStl", "Mesh Interchange", &[]),
        ("exportGlb", "Mesh Interchange", &[]),
        ("exportObj", "Mesh Interchange", &[]),
        ("exportJson", "Mesh Interchange", &[]),
    ];
    for &(operation, group, parameters) in definitions {
        let id = format!("brep.mesh.{operation}");
        let mut inputs = Vec::new();
        if !matches!(operation, "construct" | "importObj" | "importStl" | "importGlb" | "box" | "plane" | "torus" | "uvSphere" | "sphere" | "cylinder" | "cone" | "fromBrep") { inputs.push(ChannelSpec::requires("mesh", &[&id]).with_value_types(&["mesh"])); }
        if matches!(operation,"combine"|"intersect"|"difference"|"union") { inputs.push(ChannelSpec::requires("other", &[&id]).with_value_types(&["mesh"])); }
        if operation == "construct" { inputs.push(ChannelSpec::text_default("data", r#"{"vertices":[[0,0,0],[1,0,0],[0,1,0]],"faces":[[0,1,2]]}"#, &[&id])); }
        if operation == "importObj" { inputs.push(ChannelSpec::text_default("data", "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n", &[&id])); }
        if matches!(operation, "importStl" | "importGlb") { inputs.push(ChannelSpec::requires("data", &[&id]).with_value_types(&["text"])); }
        if operation == "fromBrep" { inputs.push(geometry_channel("geometry", &id)); }
        if matches!(operation, "extrude" | "inset" | "subdivide" | "flip" | "deleteFaces" | "moveVertices" | "loopCut" | "bevel" | "dissolveEdges") {
            inputs.push(ChannelSpec::requires(match operation { "moveVertices" => "vertices", "loopCut" | "bevel" | "dissolveEdges" => "edges", _ => "faces" }, &[&id]).with_value_types(&["text"]).with_default(Value::Dictionary(text_dictionary("[0]"))));
        }
        if operation == "bridge" { inputs.push(ChannelSpec::text_default("edges", "[0,7]", &[&id])); }
        if operation == "extrudeBoundary" { inputs.push(ChannelSpec::text_default("edges", "[0]", &[&id])); }
        for (id_suffix, selection, flag) in [("setShading", "faces", "smooth"), ("markSeams", "edges", "seam")] {
            if operation == id_suffix {
                inputs.push(ChannelSpec::text_default(selection, "[0]", &[&id]));
                inputs.push(ChannelSpec::boolean_default(flag, true, &[&id]));
            }
        }
        if matches!(operation, "moveProportional" | "snapVertices" | "mergeVertices" | "dissolveVertices") {
            inputs.push(ChannelSpec::requires("selection", &[&id]).with_value_types(&["text"]).with_default(Value::Dictionary(text_dictionary(if operation == "mergeVertices" { "[0,1]" } else { "[0]" }))));
        }
        if operation == "moveProportional" { inputs.push(vector_channel("center", &id, [0.0; 3])); }
        if operation == "mergeVertices" { inputs.push(ChannelSpec::requires("mode", &[&id]).with_value_types(&["text"]).with_default(Value::Dictionary(text_dictionary("center")))); }
        if operation == "mirror" { inputs.push(ChannelSpec::requires("axis", &[&id]).with_value_types(&["text"]).with_default(Value::Dictionary(text_dictionary("x")))); }
        if operation.ends_with("Components") {
            for (key, value) in [("mode", "vertex"), ("selection", "[0]")] { inputs.push(ChannelSpec::requires(key, &[&id]).with_value_types(&["text"]).with_default(Value::Dictionary(text_dictionary(value)))); }
            if operation != "translateComponents" {
                inputs.push(ChannelSpec::requires("pivot", &[&id]).with_value_types(&["text"]).with_default(Value::Dictionary(text_dictionary("selection"))));
                inputs.push(ChannelSpec::requires("center", &[&id]).with_value_types(&["point", "vector"]).with_default(Value::Dictionary(point_dictionary([0.0; 3]))));
            }
        }
        if operation == "knifeCut" {
            for (key, point) in [("start", [0.0, -1.0, 0.0]), ("end", [0.0, 1.0, 0.0])] {
                inputs.push(ChannelSpec::requires(key, &[&id]).with_value_types(&["point", "vector"]).with_default(Value::Dictionary(point_dictionary(point))));
            }
        }
        match operation {
            "transform"=>{let identity=[1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0];let list=identity.into_iter().enumerate().fold(Dictionary::with_schema("list"),|list,(index,value)|list.insert(index.to_string(),Value::Dictionary(number_dictionary(value))));let mut channel=ChannelSpec::named("MA","mat","matrix","Matrix").with_operators(vec![id.clone()]).with_value_types(&["list"]).with_item_types(&["number"]).with_default(Value::Dictionary(list));channel.cardinality=neural_engine::Cardinality::Exactly(16);inputs.push(channel);},
            "translate" | "moveVertices" | "translateComponents" | "moveProportional" | "extrudeBoundary" => inputs.push(vector_channel("offset", &id, [0.0, 0.0, 1.0])),
            "rotate" | "rotateComponents" => inputs.push(vector_channel("axis", &id, [0.0, 0.0, 1.0])),
            "scale" | "scaleComponents" => inputs.push(vector_channel("factor", &id, [1.0, 1.0, 1.0])),
            _ => {}
        }
        inputs.extend(parameters.iter().map(|(key, value)| number_channel(key, &id, *value)));
        let (outputs, produced) = match operation {
            "analyze" => {
                let mut channels: Vec<_> = ["vertices", "faces", "edges", "triangles", "boundaryEdges", "nonManifoldEdges", "inconsistentEdges", "degenerateTriangles", "area", "volume"].iter().map(|&key| ChannelSpec::named(key, key, key, key).with_value_types(&["number"])).collect();
                for channel in &mut channels { if channel.name == "volume" { channel.cardinality = neural_engine::Cardinality::ZeroOrOne; } }
                channels.extend([out_point("Minimum"), out_point("Maximum")].into_iter().zip(["minimum", "maximum"]).map(|(mut channel, name)| { channel.name = name.into(); channel }));
                (channels, vec!["number", "point"])
            }
            "inspectVertex" => (vec![out_point("VertexPosition")], vec!["point"]),
            "inspectEdge" => (vec![ChannelSpec::named("S", "Start", "start", "EdgeStart").with_value_types(&["point"]), ChannelSpec::named("E", "End", "end", "EdgeEnd").with_value_types(&["point"]), out_length()], vec!["point", "number"]),
            "inspectFace" => (vec![ChannelSpec::named("V", "Verts", "vertices", "FaceVertices").with_value_types(&["text"]), out_normal("FaceNormal"), out_center().with_value_types(&["point"])], vec!["text", "vector", "point"]),
            "toBrep" => (vec![out_geometry("FacetedGeometry")], vec!["geometry"]),
            "exportStl" => (vec![ChannelSpec::named("STL", "STL", "stl", "BinaryStl").with_value_types(&["text"])], vec!["text"]),
            "exportGlb" => (vec![ChannelSpec::named("GLB", "GLB", "glb", "BinaryGlb").with_value_types(&["text"])], vec!["text"]),
            "exportObj" | "exportJson" => (vec![ChannelSpec::named("T", "Text", "text", "MeshText").with_value_types(&["text"])], vec!["text"]),
            _ => (vec![ChannelSpec::named("M", "Mesh", "meshOut", "PolygonMesh").with_value_types(&["mesh"])], vec!["mesh"]),
        };
        register_untyped(registry, describe(operator_info_with_outputs(&id, "", "", "", "", inputs, outputs, &[group])), Box::new(MeshOperation(operation, session.capture())), &produced);
    }
}
