//! 📐️ The plan linework of every storey as layered polylines and texts, the neutral form the CAD leaves (DXF, DWG) write: metres, true plan coordinates, `z` the storey elevation, one layer per storey and depicted kind.
//! Fills and hatches become their outlines.

use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanText, PlanVertex};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;

/// 📏️ The text height written for an anchor that states none, in metres.
pub const DEFAULT_TEXT_HEIGHT: f64 = 0.2;

/// 〰️ One stroked path on a layer; a vertex is `[x, y, bulge]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub layer: String,
    pub elevation: f64,
    pub closed: bool,
    pub vertices: Vec<[f64; 3]>,
}

/// 🔤️ One line of text on a layer; `rotation` is in radians, counterclockwise.
#[derive(Clone, Debug, PartialEq)]
pub struct Caption {
    pub layer: String,
    pub at: [f64; 3],
    pub height: f64,
    pub rotation: f64,
    pub value: String,
}

/// 🗺️ The whole drawing: layer names in first-use order, strokes and captions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanDrawing {
    pub layers: Vec<String>,
    pub strokes: Vec<Stroke>,
    pub captions: Vec<Caption>,
}

/// 🏷️ A layer name accepted by every CAD reader: letters, digits, `-` and `_`.
pub fn layer_name(storey: &str, kind: &str) -> String {
    format!("{storey}-{kind}").chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

fn points(vertices: &[PlanVertex]) -> Vec<[f64; 3]> {
    vertices.iter().map(|v| [v.x, v.y, v.bulge]).collect()
}

fn captions(layer: &str, elevation: f64, text: &PlanText) -> Vec<Caption> {
    let height = if text.height > 0.0 { text.height } else { DEFAULT_TEXT_HEIGHT };
    let (sin, cos) = text.rotation.sin_cos();
    let measure = text.measure.map(|area| format!("{area:.2} m2"));
    [Some(text.label.clone()), Some(text.detail.clone()), measure]
        .into_iter()
        .flatten()
        .filter(|value| !value.is_empty())
        .enumerate()
        .map(|(row, value)| {
            let down = row as f64 * height * 1.5;
            Caption { layer: layer.to_string(), at: [text.x + down * sin, text.y - down * cos, elevation], height, rotation: text.rotation, value }
        })
        .collect()
}

/// 🗺️ The drawing of every storey of an inference.
pub fn plan_drawing(inferred: &ModelInference) -> PlanDrawing {
    let mut drawing = PlanDrawing::default();
    let layer = |layers: &mut Vec<String>, storey: &str, kind: String| {
        let name = layer_name(storey, &kind);
        if !layers.contains(&name) {
            layers.push(name.clone());
        }
        name
    };
    for (storey, plan) in &inferred.plan_linework {
        let elevation = plan.cut_elevation - plan.cut_height;
        for region in &plan.regions {
            let name = layer(&mut drawing.layers, storey, format!("{:?}", region.kind));
            for loop_ in std::iter::once(&region.outer).chain(&region.holes) {
                drawing.strokes.push(Stroke { layer: name.clone(), elevation, closed: true, vertices: points(loop_) });
            }
        }
        for line in &plan.polylines {
            let name = layer(&mut drawing.layers, storey, format!("{:?}", line.kind));
            drawing.strokes.push(Stroke { layer: name, elevation, closed: line.closed, vertices: points(&line.vertices) });
        }
        for text in &plan.texts {
            let name = layer(&mut drawing.layers, storey, format!("{:?}", text.kind));
            drawing.captions.extend(captions(&name, elevation, text));
        }
    }
    drawing
}

/// ⚠️ What a CAD file does not keep of the model.
pub fn notes() -> Vec<String> {
    vec!["only the plan linework of each storey is written, not the three-dimensional model".to_string(), "fills and hatches are written as outlines".to_string()]
}
