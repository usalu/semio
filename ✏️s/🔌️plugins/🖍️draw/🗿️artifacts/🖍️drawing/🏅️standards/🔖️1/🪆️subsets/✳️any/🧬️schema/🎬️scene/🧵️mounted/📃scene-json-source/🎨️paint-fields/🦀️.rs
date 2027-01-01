//! 🎨️ Borrowed Draw paint and path fields for controlled scene JSON.
use super::SceneJsonValue;
use semio_framework_pack_json::JsonWriteNode;
use semio_framework_value::{Number,ValueError};
use semio_s_artifact_draw_drawing_model::{FillStyle,GradientStop,PathSegment,StrokeStyle};

const SOLID: &[&str] = &["kind","color"];
const LINEAR: &[&str] = &["kind","x1","y1","x2","y2","stops"];
const RADIAL: &[&str] = &["kind","cx","cy","r","stops"];
const CONIC: &[&str] = &["kind","cx","cy","angle","stops"];
const PATTERN: &[&str] = &["kind","asset","width","height","transform","opacity"];
const STOP: &[&str] = &["offset","color"];
const STROKE: [&str; 11] = ["color","width","cap","join","dash","miterLimit","dashOffset","align","startArrow","endArrow","paint"];
const MOVE: &[&str] = &["kind","to"];
const QUAD: &[&str] = &["kind","ctrl","to"];
const CUBIC: &[&str] = &["kind","ctrl1","ctrl2","to"];
const ARC: &[&str] = &["kind","rx","ry","rotation","largeArc","sweep","to"];
const CLOSE: &[&str] = &["kind"];

fn absent() -> ValueError { ValueError::invariant("drawing.scene.paint-path") }
fn scalar(value:f64) -> SceneJsonValue<'static> {
    SceneJsonValue::Node(if value.is_finite() { JsonWriteNode::Number(Number::Float(value)) } else { JsonWriteNode::Null })
}
fn text(value:&'static str) -> SceneJsonValue<'static> { SceneJsonValue::Node(JsonWriteNode::String(value)) }
fn boolean(value:bool) -> SceneJsonValue<'static> { SceneJsonValue::Node(JsonWriteNode::Bool(value)) }

fn numbers(values:&[f64], path:&[usize]) -> Result<SceneJsonValue<'static>,ValueError> {
    match path {
        [] => Ok(SceneJsonValue::Node(JsonWriteNode::Array(values.len()))),
        [index] => values.get(*index).copied().map(scalar).ok_or_else(absent),
        _ => Err(absent()),
    }
}

fn stop<'a>(value:&'a GradientStop, path:&[usize]) -> Result<SceneJsonValue<'a>,ValueError> {
    match path {
        [] => Ok(SceneJsonValue::Object(STOP)),
        [0] => Ok(scalar(value.offset)),
        [1, rest @ ..] => numbers(&value.color,rest),
        _ => Err(absent()),
    }
}

pub(super) fn fill<'a>(value:&'a FillStyle, path:&[usize]) -> Result<SceneJsonValue<'a>,ValueError> {
    match value {
        FillStyle::Solid { color } => match path {
            [] => Ok(SceneJsonValue::Object(SOLID)),
            [0] => Ok(text("solid")),
            [1, rest @ ..] => numbers(color,rest),
            _ => Err(absent()),
        },
        FillStyle::LinearGradient { x1,y1,x2,y2,stops } => match path {
            [] => Ok(SceneJsonValue::Object(LINEAR)),
            [0] => Ok(text("linearGradient")),
            [1] => Ok(scalar(*x1)), [2] => Ok(scalar(*y1)), [3] => Ok(scalar(*x2)), [4] => Ok(scalar(*y2)),
            [5] => Ok(SceneJsonValue::Node(JsonWriteNode::Array(stops.len()))),
            [5,index,rest @ ..] => stop(stops.get(*index).ok_or_else(absent)?,rest),
            _ => Err(absent()),
        },
        FillStyle::RadialGradient { cx,cy,r,stops } => match path {
            [] => Ok(SceneJsonValue::Object(RADIAL)),
            [0] => Ok(text("radialGradient")),
            [1] => Ok(scalar(*cx)), [2] => Ok(scalar(*cy)), [3] => Ok(scalar(*r)),
            [4] => Ok(SceneJsonValue::Node(JsonWriteNode::Array(stops.len()))),
            [4,index,rest @ ..] => stop(stops.get(*index).ok_or_else(absent)?,rest),
            _ => Err(absent()),
        },
        FillStyle::ConicGradient { cx,cy,angle,stops } => match path {
            [] => Ok(SceneJsonValue::Object(CONIC)),
            [0] => Ok(text("conicGradient")),
            [1] => Ok(scalar(*cx)), [2] => Ok(scalar(*cy)), [3] => Ok(scalar(*angle)),
            [4] => Ok(SceneJsonValue::Node(JsonWriteNode::Array(stops.len()))),
            [4,index,rest @ ..] => stop(stops.get(*index).ok_or_else(absent)?,rest),
            _ => Err(absent()),
        },
        FillStyle::Pattern { asset,width,height,transform,opacity } => match path {
            [] => Ok(SceneJsonValue::Object(if opacity.is_some() { PATTERN } else { &PATTERN[..5] })),
            [0] => Ok(text("pattern")),
            [1] => Ok(SceneJsonValue::Node(JsonWriteNode::NativeString(asset))),
            [2] => Ok(scalar(*width)), [3] => Ok(scalar(*height)),
            [4,rest @ ..] => numbers(transform,rest),
            [5] => opacity.map(scalar).ok_or_else(absent),
            _ => Err(absent()),
        },
    }
}

pub(super) fn stroke<'a>(value:&'a StrokeStyle, path:&[usize]) -> Result<SceneJsonValue<'a>,ValueError> {
    let present=[true,true,true,true,value.dash.is_some(),true,value.dash_offset.is_some(),value.align.is_some(),value.start_arrow.is_some(),value.end_arrow.is_some(),value.paint.is_some()];
    match path {
        [] => Ok(SceneJsonValue::Object(stroke_members(&present))),
        [at,rest @ ..] => match (present.iter().enumerate().filter(|(_,present)|**present).map(|(index,_)|index).nth(*at).ok_or_else(absent)?,rest) {
            (0,rest) => numbers(&value.color,rest),
            (1,[]) => Ok(scalar(value.width)),
            (2,[]) => Ok(text(value.cap.as_str())),
            (3,[]) => Ok(text(value.join.as_str())),
            (4,[]) => Ok(SceneJsonValue::Node(JsonWriteNode::Array(value.dash.as_ref().ok_or_else(absent)?.len()))),
            (4,[index]) => value.dash.as_ref().and_then(|dash|dash.get(*index)).copied().map(scalar).ok_or_else(absent),
            (5,[]) => Ok(scalar(value.miter_limit.unwrap_or(semio_s_artifact_draw_drawing_model::stroke::DEFAULT_MITER_LIMIT))),
            (6,[]) => value.dash_offset.map(scalar).ok_or_else(absent),
            (7,[]) => value.align.map(|align|text(align.as_str())).ok_or_else(absent),
            (8,[]) => value.start_arrow.map(|arrow|text(arrow.as_str())).ok_or_else(absent),
            (9,[]) => value.end_arrow.map(|arrow|text(arrow.as_str())).ok_or_else(absent),
            (10,rest) => fill(value.paint.as_ref().ok_or_else(absent)?,rest),
            _ => Err(absent()),
        },
    }
}

/// 🗝️ The borrowed member names of one stroke: every optional member is listed only when present.
fn stroke_members(present:&[bool;11]) -> &'static [&'static str] {
    static SETS: std::sync::OnceLock<Vec<Vec<&'static str>>> = std::sync::OnceLock::new();
    let key=present[4..].iter().enumerate().fold(0,|key,(bit,present)|key|usize::from(*present)<<bit);
    &SETS.get_or_init(||(0..128).map(|key|STROKE.iter().enumerate().filter(|(at,_)|*at<4||key>>(at-4)&1==1).map(|(_,name)|*name).collect()).collect())[key]
}

pub(super) fn segment<'a>(value:&'a PathSegment, path:&[usize]) -> Result<SceneJsonValue<'a>,ValueError> {
    match value {
        PathSegment::Move { to } | PathSegment::Line { to } => match path {
            [] => Ok(SceneJsonValue::Object(MOVE)),
            [0] => Ok(text(if matches!(value,PathSegment::Move { .. }) { "move" } else { "line" })),
            [1,rest @ ..] => numbers(to,rest),
            _ => Err(absent()),
        },
        PathSegment::Quad { ctrl,to } => match path {
            [] => Ok(SceneJsonValue::Object(QUAD)), [0] => Ok(text("quad")),
            [1,rest @ ..] => numbers(ctrl,rest), [2,rest @ ..] => numbers(to,rest),
            _ => Err(absent()),
        },
        PathSegment::Cubic { ctrl1,ctrl2,to } => match path {
            [] => Ok(SceneJsonValue::Object(CUBIC)), [0] => Ok(text("cubic")),
            [1,rest @ ..] => numbers(ctrl1,rest), [2,rest @ ..] => numbers(ctrl2,rest), [3,rest @ ..] => numbers(to,rest),
            _ => Err(absent()),
        },
        PathSegment::Arc { rx,ry,rotation,large_arc,sweep,to } => match path {
            [] => Ok(SceneJsonValue::Object(ARC)), [0] => Ok(text("arc")),
            [1] => Ok(scalar(*rx)), [2] => Ok(scalar(*ry)), [3] => Ok(scalar(*rotation)),
            [4] => Ok(boolean(*large_arc)), [5] => Ok(boolean(*sweep)), [6,rest @ ..] => numbers(to,rest),
            _ => Err(absent()),
        },
        PathSegment::Close => match path {
            [] => Ok(SceneJsonValue::Object(CLOSE)), [0] => Ok(text("close")), _ => Err(absent()),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn collect<'a>(read: &impl Fn(&[usize]) -> Result<SceneJsonValue<'a>, ValueError>, path: &mut Vec<usize>) -> Value {
        match read(path).unwrap() {
            SceneJsonValue::Object(keys) => {
                let mut object = serde_json::Map::new();
                for (i, key) in keys.iter().enumerate() {
                    path.push(i);
                    object.insert((*key).to_owned(), collect(read, path));
                    path.pop();
                }
                Value::Object(object)
            }
            SceneJsonValue::Node(JsonWriteNode::Array(len)) => {
                let mut array = Vec::new();
                for i in 0..len {
                    path.push(i);
                    array.push(collect(read, path));
                    path.pop();
                }
                Value::Array(array)
            }
            SceneJsonValue::Node(JsonWriteNode::String(value)) => json!(value),
            SceneJsonValue::Node(JsonWriteNode::Number(Number::Float(value))) => json!(value),
            SceneJsonValue::Node(JsonWriteNode::Bool(value)) => json!(value),
            SceneJsonValue::Node(JsonWriteNode::Null) => Value::Null,
            _ => panic!("unexpected paint field node"),
        }
    }

    #[test]
    fn borrowed_fields_match_serde() {
        let fixture: Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🎨️fill/🔣️.json")).unwrap();
        for row in fixture.as_array().unwrap() {
            for field in ["before", "after"] {
                if !row[field].is_null() {
                    let value: FillStyle = serde_json::from_value(row[field].clone()).unwrap();
                    assert_eq!(collect(&|path| fill(&value, path), &mut Vec::new()), serde_json::to_value(&value).unwrap());
                    assert!(fill(&value, &[usize::MAX]).is_err());
                }
            }
        }
        let cases = json!([
            {"kind":"solid","color":[0.2,0.3,0.4,1.0]},
            {"kind":"radialGradient","cx":2.0,"cy":3.0,"r":4.0,"stops":[]}
        ]);
        for row in cases.as_array().unwrap() {
            let value: FillStyle = serde_json::from_value(row.clone()).unwrap();
            assert_eq!(collect(&|path| fill(&value, path), &mut Vec::new()), serde_json::to_value(&value).unwrap());
        }
        for row in json!([
            {"color":[0.1,0.2,0.3,1.0],"width":2.0,"cap":"butt","join":"miter"},
            {"color":[1.0,0.2,0.3,0.4],"width":3.0,"cap":"round","join":"bevel","dash":[]},
            {"color":[1.0,0.2,0.3,0.4],"width":3.0,"cap":"square","join":"round","dash":[2.0,3.0]}
        ]).as_array().unwrap() {
            let value: StrokeStyle = serde_json::from_value(row.clone()).unwrap();
            let mut expected = serde_json::to_value(&value).unwrap();
            expected["miterLimit"] = json!(value.miter_limit.unwrap_or(semio_s_artifact_draw_drawing_model::stroke::DEFAULT_MITER_LIMIT));
            assert_eq!(collect(&|path| stroke(&value, path), &mut Vec::new()), expected);
            assert!(stroke(&value, &[usize::MAX]).is_err());
        }
        for row in json!([
            {"kind":"move","to":[1.0,2.0]}, {"kind":"line","to":[3.0,4.0]},
            {"kind":"quad","ctrl":[1.0,2.0],"to":[3.0,4.0]},
            {"kind":"cubic","ctrl1":[1.0,2.0],"ctrl2":[3.0,4.0],"to":[5.0,6.0]},
            {"kind":"arc","rx":1.0,"ry":2.0,"rotation":3.0,"largeArc":true,"sweep":false,"to":[4.0,5.0]},
            {"kind":"close"}
        ]).as_array().unwrap() {
            let value: PathSegment = serde_json::from_value(row.clone()).unwrap();
            assert_eq!(collect(&|path| segment(&value, path), &mut Vec::new()), serde_json::to_value(&value).unwrap());
            assert!(segment(&value, &[usize::MAX]).is_err());
        }
    }
    #[test]
    fn mounted_stroke_projects_the_authored_miter_default() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/📐️miter-default.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let mut input = fixture["stroke"].clone();
            if let Some(value) = row.get("authored") { input["miterLimit"] = value.clone(); }
            let value: StrokeStyle = serde_json::from_value(input).unwrap();
            let projected = collect(&|path| stroke(&value, path), &mut Vec::new());
            assert_eq!(projected["miterLimit"].as_f64().unwrap(), row["effective"].as_f64().unwrap(), "{}", row["name"]);
        }
    }

}
