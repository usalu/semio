//! 🧪️ The appearance fixture `🧫️fixtures/🎨️appearance`: colour inheritance, the linear colour of glTF and the STEP styles.

use super::{cad_linear_channel, cad_step_with_colors};
use semio_s_artifact_cad_cad_model::geometry::{cad_presented_objects, CadObject, CadObjectName, CadStyling};
use semio_s_artifact_cad_cad_model::snapshot::{cad_color_channels, CadLayer};

const FIXTURE: &str = include_str!("../../../🧪️tests/🧫️fixtures/🎨️appearance/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(FIXTURE).expect("appearance fixture")
}

fn decoded<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("appearance fixture row")
}

#[test]
fn colour_and_material_are_inherited_from_the_layer_when_unset() {
    let layers: Vec<CadLayer> = fixture()["layers"].as_array().expect("layers").iter().map(decoded).collect();
    for case in fixture()["cases"].as_array().expect("cases") {
        let styling: CadStyling = decoded(&case["styling"]);
        let object = CadObject { id: "object".into(), label: CadObjectName::literal("object"), typology: "spatial.shape.primitive.box".into(), visible: true, locked: false, origin: [0.0; 3], orientation: None, scale: None, mesh_url: None, extent: None, solid_handle: None, primitives: Vec::new(), styling };
        let shown = cad_presented_objects(&[object], &layers).remove(0);
        assert_eq!(shown.styling.color.as_deref(), case["color"].as_str(), "{}", case["name"]);
        assert_eq!(shown.styling.material.as_deref(), case["material"].as_str(), "{}", case["name"]);
    }
}

#[test]
fn gltf_colours_are_linear_and_step_styles_the_coloured_solids() {
    for row in fixture()["linear"].as_array().expect("linear") {
        let channels = cad_color_channels(row["color"].as_str().expect("color")).expect("colour");
        for (channel, expected) in channels.into_iter().zip(row["linear"].as_array().expect("linear")) {
            assert!((cad_linear_channel(channel) - expected.as_f64().expect("number")).abs() < 1e-6, "{row}");
        }
    }
    let step = &fixture()["step"];
    let colors: Vec<Option<[f64; 3]>> = step["colors"].as_array().expect("colors").iter().map(|color| color.as_array().map(|channels| [0, 1, 2].map(|at| channels[at].as_f64().expect("number")))).collect();
    let input = step["input"].as_str().expect("input");
    let added: String = step["added"].as_array().expect("added").iter().map(|line| format!("{}\n", line.as_str().expect("line"))).collect();
    let at = input.rfind("ENDSEC;").expect("data section");
    assert_eq!(cad_step_with_colors(input, &colors), format!("{}{added}{}", &input[..at], &input[at..]));
    assert_eq!(cad_step_with_colors(input, &colors[..1]), input);
}
