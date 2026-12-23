//! 🧊️ The box, sloped, mitred or round body one part of a preview or a `construct.*` commit describes.
//! @see [`super::construct::parts`]

use super::scene::Point;
use super::vec3_json;
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_interaction_spec::as_point;

/// 📦️ One box of a `parts` preview or a `construct.*` commit: `origin` is the minimum corner before the yaw about it.
#[derive(Clone, Debug, PartialEq)]
pub struct PartBox {
    pub origin: Point,
    pub extent: Point,
    pub yaw: f64,
    /// ⛰️ How much higher the far edge along the depth sits than the near one, metres.
    pub rise: f64,
    /// 📐️ How far along the width the far corners sit beside the near ones, at the start and at the end, metres.
    pub mitre: [f64; 2],
    /// ⭕️ A vertical cylinder in the box: its axis through the middle of the plan square, its diameter the width.
    pub round: bool,
    pub typology: Option<String>,
    pub label: Option<String>,
}

impl PartBox {
    pub fn read(value: &DslValue) -> Option<Self> {
        let text = |key: &str| value.get(key).and_then(DslValue::as_str).map(str::to_string);
        let extent = as_point(value.get("extent")?)?;
        let mitre = match value.get("mitre").filter(|mitre| !mitre.is_null()) {
            None => [0.0; 2],
            Some(mitre) => match mitre.as_array()? {
                [start, end] => [start.as_f64().filter(|start| start.is_finite())?, end.as_f64().filter(|end| end.is_finite())?],
                _ => return None,
            },
        };
        let round = match value.get("shape").filter(|shape| !shape.is_null()) {
            None => false,
            Some(shape) => match shape.as_str()? {
                "box" => false,
                "cylinder" => true,
                _ => return None,
            },
        };
        let rise = match value.get("rise").filter(|rise| !rise.is_null()) {
            None => 0.0,
            Some(rise) => rise.as_f64().filter(|rise| rise.is_finite())?,
        };
        if round && ((extent[0] - extent[1]).abs() > 1e-6 || rise != 0.0 || mitre != [0.0; 2]) {
            return None;
        }
        (extent.iter().all(|side| *side > 1e-6) && extent[0] + mitre[1] - mitre[0] > 1e-6).then_some(Self {
            mitre,
            round,
            rise,
            origin: as_point(value.get("origin")?)?,
            extent,
            yaw: value.get("yaw").and_then(DslValue::as_f64).unwrap_or(0.0),
            typology: text("typology"),
            label: text("label"),
        })
    }

    /// 🔣️ The part as the display value `read` takes back.
    pub fn value(&self) -> DslValue {
        let mut fields = vec![("origin".to_string(), vec3_json(self.origin)), ("extent".to_string(), vec3_json(self.extent)), ("yaw".to_string(), DslValue::float(self.yaw))];
        if self.rise != 0.0 {
            fields.push(("rise".to_string(), DslValue::float(self.rise)));
        }
        if self.mitre != [0.0; 2] {
            fields.push(("mitre".to_string(), DslValue::Array(self.mitre.iter().map(|shift| DslValue::float(*shift)).collect())));
        }
        if self.round {
            fields.push(("shape".to_string(), DslValue::String("cylinder".into())));
        }
        fields.extend(self.typology.iter().map(|typology| ("typology".to_string(), DslValue::String(typology.clone()))));
        fields.extend(self.label.iter().map(|label| ("label".to_string(), DslValue::String(label.clone()))));
        DslValue::Object(fields)
    }

    /// 🧮️ The volume of the body the part makes.
    pub fn volume(&self) -> f64 {
        let [width, depth, height] = self.extent;
        let plain = (width + (self.mitre[1] - self.mitre[0]) * 0.5) * depth * height;
        if self.round { plain * std::f64::consts::FRAC_PI_4 } else { plain }
    }

    /// 🗺️ Points whose bounds are the bounds of the body: the corners of a box, the square around a cylinder's circle.
    pub fn extremes(&self) -> [Point; 8] {
        if !self.round {
            return self.corners();
        }
        let radius = self.extent[0] * 0.5;
        let axis = self.axis();
        std::array::from_fn(|at| [axis[0] + if at & 1 == 0 { -radius } else { radius }, axis[1] + if at & 2 == 0 { -radius } else { radius }, axis[2] + if at & 4 == 0 { 0.0 } else { self.extent[2] }])
    }

    /// 📍️ The foot of a cylinder's axis.
    pub fn axis(&self) -> Point {
        let (sine, cosine) = self.yaw.sin_cos();
        let radius = self.extent[0] * 0.5;
        [self.origin[0] + radius * (cosine - sine), self.origin[1] + radius * (sine + cosine), self.origin[2]]
    }

    /// 📐️ The eight corners, `(0,0) (w,0) (w,d) (0,d)` bottom then top, the far edge lifted by `rise` and its ends
    /// shifted along the width by `mitre`.
    pub fn corners(&self) -> [Point; 8] {
        let (sine, cosine) = self.yaw.sin_cos();
        let [width, depth, height] = self.extent;
        std::array::from_fn(|at| {
            let v = if at % 4 >= 2 { depth } else { 0.0 };
            let u = if matches!(at % 4, 1 | 2) { width + self.mitre[1] * v / depth } else { self.mitre[0] * v / depth };
            let w = if at >= 4 { height } else { 0.0 };
            [self.origin[0] + u * cosine - v * sine, self.origin[1] + u * sine + v * cosine, self.origin[2] + w + self.rise * v / depth]
        })
    }
}
