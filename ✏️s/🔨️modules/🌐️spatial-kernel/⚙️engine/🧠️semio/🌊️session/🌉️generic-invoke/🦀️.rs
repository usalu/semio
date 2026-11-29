//! 🌉️ Generic invoke: the `brep_invoke` argument readers and result writers.

use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_framework_3d_brep_representation::contract::Vec3;

#[path = "⚠️errors/🦀️.rs"]
mod errors;
pub use errors::BrepModuleError;

// #region 🔖️GenericInvoke
/// 🌉️ `brep_invoke` argument/result JSON shape: `{"error": "..."}` on failure, otherwise one of
/// `{"handle": "..."}` / `{"handles": [...]}` / `{"value": ...}` / a raw `MeshTransfer` object /
/// `{"vertices": [...], "edges": [...], "faces": [...], "shells": [...]}` for `deconstruct`.
pub fn invoke_args(args_json: &str) -> Result<semio_framework_pack_json::Value, BrepModuleError> {
    semio_framework_pack_json::parse(args_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| BrepModuleError::InvalidArgs(error.to_string()))
}

fn arg_f64(args: &semio_framework_pack_json::Value, key: &str) -> Result<f64, BrepModuleError> {
    args.get(key).and_then(|value| value.as_f64()).ok_or_else(|| BrepModuleError::InvalidArgs(format!("missing number {key}")))
}

fn arg_f64_or(args: &semio_framework_pack_json::Value, key: &str, fallback: f64) -> f64 {
    args.get(key).and_then(|value| value.as_f64()).unwrap_or(fallback)
}

fn arg_usize(args: &semio_framework_pack_json::Value, key: &str) -> Result<usize, BrepModuleError> {
    args.get(key).and_then(|value| value.as_u64()).map(|value| value as usize).ok_or_else(|| BrepModuleError::InvalidArgs(format!("missing integer {key}")))
}

fn arg_bool_or(args: &semio_framework_pack_json::Value, key: &str, fallback: bool) -> bool {
    args.get(key).and_then(|value| value.as_bool()).unwrap_or(fallback)
}

fn arg_string(args: &semio_framework_pack_json::Value, key: &str) -> Result<String, BrepModuleError> {
    args.get(key).and_then(|value| value.as_str()).map(str::to_string).ok_or_else(|| BrepModuleError::InvalidArgs(format!("missing string {key}")))
}

fn value_vec3(value: &semio_framework_pack_json::Value) -> Result<Vec3, BrepModuleError> {
    let items = value.as_array().ok_or_else(|| BrepModuleError::InvalidArgs("expected a 3-number array".to_string()))?;
    if items.len() != 3 {
        return Err(BrepModuleError::InvalidArgs("expected a 3-number array".to_string()));
    }
    let axis = |index: usize| items[index].as_f64().ok_or_else(|| BrepModuleError::InvalidArgs("expected a 3-number array".to_string()));
    Ok([axis(0)?, axis(1)?, axis(2)?])
}

fn arg_vec3(args: &semio_framework_pack_json::Value, key: &str) -> Result<Vec3, BrepModuleError> {
    let value = args.get(key).ok_or_else(|| BrepModuleError::InvalidArgs(format!("missing point {key}")))?;
    value_vec3(value)
}

fn arg_points(args: &semio_framework_pack_json::Value, key: &str) -> Result<Vec<Vec3>, BrepModuleError> {
    let items = args.get(key).and_then(|value| value.as_array()).ok_or_else(|| BrepModuleError::InvalidArgs(format!("missing point array {key}")))?;
    items.iter().map(value_vec3).collect()
}

pub fn arg_handle(args: &semio_framework_pack_json::Value, key: &str) -> Result<GeometryHandle, BrepModuleError> {
    arg_string(args, key).map(GeometryHandle)
}

pub fn arg_handles(args: &semio_framework_pack_json::Value, key: &str) -> Result<Vec<GeometryHandle>, BrepModuleError> {
    let items = args.get(key).and_then(|value| value.as_array()).ok_or_else(|| BrepModuleError::InvalidArgs(format!("missing handle array {key}")))?;
    items.iter().map(|item| item.as_str().map(|text| GeometryHandle(text.to_string())).ok_or_else(|| BrepModuleError::InvalidArgs(format!("{key} entries must be strings")))).collect()
}

fn handle_result(handle: GeometryHandle) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::object([("handle".to_string(), semio_framework_pack_json::Value::String(handle.0))])
}

fn number_result(value: f64) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::object([("value".to_string(), semio_framework_pack_json::Value::Number(semio_framework_pack_json::Number::Float(value)))])
}

fn vec3_result(value: Vec3) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::object([(
        "value".to_string(),
        semio_framework_pack_json::array(value.into_iter().map(semio_framework_pack_json::Number::Float).map(semio_framework_pack_json::Value::Number)),
    )])
}

pub fn unit_result() -> semio_framework_pack_json::Value {
    semio_framework_pack_json::object([])
}

fn topology_result(topology: semio_framework_3d_brep_engine::BrepTopology) -> semio_framework_pack_json::Value {
    let handle_array = |handles: Vec<GeometryHandle>| semio_framework_pack_json::array(handles.into_iter().map(|handle| semio_framework_pack_json::Value::String(handle.0)));
    semio_framework_pack_json::object([
        ("vertices".to_string(), handle_array(topology.vertices)),
        ("edges".to_string(), handle_array(topology.edges)),
        ("faces".to_string(), handle_array(topology.faces)),
        ("shells".to_string(), handle_array(topology.shells)),
    ])
}

fn mesh_result(mesh: &semio_framework_3d_brep_representation::contract::MeshTransfer) -> semio_framework_pack_json::Value {
    semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(mesh))
}

// #endregion 🔖️GenericInvoke

/// 🔀️ Dispatches a kernel operation after the caller acquires its session authority.
pub fn invoke_kernel(kernel: &mut Brep, method: &str, args: &semio_framework_pack_json::Value) -> Result<Option<semio_framework_pack_json::Value>, BrepModuleError> {
    let result = match method {
        "box" => {
            kernel.box_prim(arg_f64(args, "width")?, arg_f64(args, "depth")?, arg_f64(args, "height")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "sphere" => {
            kernel.sphere_prim(arg_f64(args, "radius")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "cylinder" => {
            kernel.cylinder_prim(arg_f64(args, "radius")?, arg_f64(args, "height")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "cone" => {
            kernel.cone_prim(arg_f64(args, "radius")?, arg_f64(args, "height")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "lineCurve" => {
            kernel.line_curve(arg_vec3(args, "start")?, arg_vec3(args, "end")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "circleCurve" => {
            kernel.circle_curve(arg_vec3(args, "center")?, arg_vec3(args, "normal")?, arg_f64(args, "radius")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "arcCurve" => {
            kernel
                .arc_curve(arg_vec3(args, "center")?, arg_vec3(args, "normal")?, arg_f64(args, "radius")?, arg_f64(args, "startAngle")?, arg_f64(args, "endAngle")?)
                .map(handle_result)
                .map_err(BrepModuleError::from)
        }
        "ellipseCurve" => {
            kernel
                .ellipse_curve(arg_vec3(args, "center")?, arg_vec3(args, "normal")?, arg_f64(args, "semiMajor")?, arg_f64(args, "semiMinor")?)
                .map(handle_result)
                .map_err(BrepModuleError::from)
        }
        "interpolateCurve" => {
            kernel.interpolate_curve(&arg_points(args, "points")?, arg_usize(args, "degree")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "approximateCurve" => {
            kernel
                .approximate_curve(&arg_points(args, "points")?, arg_usize(args, "degree")?, arg_usize(args, "controlPoints")?)
                .map(handle_result)
                .map_err(BrepModuleError::from)
        }
        "polylineWire" => {
            kernel.polyline_wire(&arg_points(args, "points")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "rectangleWire" => {
            kernel.rectangle_wire(arg_f64(args, "width")?, arg_f64(args, "height")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "planarFaceFromPoints" => {
            kernel.planar_face_from_points(&arg_points(args, "points")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "planarFaceFromWire" => {
            kernel.planar_face_from_wire(&arg_handle(args, "wire")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "extrudeWire" => {
            kernel.extrude_wire(&arg_handle(args, "wire")?, arg_vec3(args, "vector")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "extrude" => {
            kernel.extrude(&arg_handle(args, "face")?, arg_vec3(args, "direction")?, arg_f64(args, "distance")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "revolve" => {
            kernel
                .revolve(&arg_handle(args, "face")?, arg_vec3(args, "axisOrigin")?, arg_vec3(args, "axisDirection")?, arg_f64(args, "angle")?)
                .map(handle_result)
                .map_err(BrepModuleError::from)
        }
        "loft" => {
            kernel.loft(&arg_handles(args, "profiles")?, arg_bool_or(args, "smooth", false)).map(handle_result).map_err(BrepModuleError::from)
        }
        "sweep" => {
            kernel.sweep(&arg_handle(args, "profile")?, &arg_handle(args, "path")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "thickenFace" => {
            kernel.thicken_face(&arg_handle(args, "face")?, arg_f64(args, "thickness")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "offsetFace" => {
            kernel.offset_face(&arg_handle(args, "face")?, arg_f64(args, "distance")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "fuse" => {
            kernel.fuse(&arg_handle(args, "a")?, &arg_handle(args, "b")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "cut" => {
            kernel.cut(&arg_handle(args, "a")?, &arg_handle(args, "b")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "intersect" => {
            kernel.intersect(&arg_handle(args, "a")?, &arg_handle(args, "b")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "translate" => {
            kernel.translate(&arg_handle(args, "shape")?, arg_vec3(args, "offset")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "rotate" => {
            kernel.rotate(&arg_handle(args, "shape")?, arg_vec3(args, "axis")?, arg_f64(args, "angle")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "rotateAbout" => {
            kernel
                .rotate_about(&arg_handle(args, "shape")?, arg_vec3(args, "origin")?, arg_vec3(args, "axis")?, arg_f64(args, "angle")?)
                .map(handle_result)
                .map_err(BrepModuleError::from)
        }
        "scale" => {
            kernel.scale(&arg_handle(args, "shape")?, arg_f64(args, "factor")?, arg_vec3(args, "center")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "mirror" => {
            kernel.mirror(&arg_handle(args, "shape")?, arg_vec3(args, "origin")?, arg_vec3(args, "normal")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "sewFaces" => {
            kernel.sew_faces(&arg_handles(args, "faces")?, arg_f64_or(args, "tolerance", 1e-6)).map(handle_result).map_err(BrepModuleError::from)
        }
        "faceFromWire" => {
            kernel.face_from_wire(&arg_handle(args, "wire")?).map(handle_result).map_err(BrepModuleError::from)
        }
        "healSolid" => {
            kernel.heal_solid(&arg_handle(args, "shape")?, arg_f64_or(args, "tolerance", 1e-6)).map(handle_result).map_err(BrepModuleError::from)
        }
        "volume" => {
            kernel.volume(&arg_handle(args, "shape")?).map(number_result).map_err(BrepModuleError::from)
        }
        "area" => {
            kernel.area(&arg_handle(args, "shape")?).map(number_result).map_err(BrepModuleError::from)
        }
        "length" => {
            kernel.length(&arg_handle(args, "shape")?).map(number_result).map_err(BrepModuleError::from)
        }
        "centerOfMass" => {
            kernel.center_of_mass(&arg_handle(args, "shape")?).map(vec3_result).map_err(BrepModuleError::from)
        }
        "distance" => {
            kernel.distance(&arg_handle(args, "a")?, &arg_handle(args, "b")?).map(number_result).map_err(BrepModuleError::from)
        }
        "deconstruct" => {
            kernel.deconstruct(&arg_handle(args, "shape")?).map(topology_result).map_err(BrepModuleError::from)
        }
        "tessellate" => {
            kernel.tessellate(&arg_handle(args, "shape")?, arg_f64_or(args, "tolerance", 1e-3)).map(|mesh| mesh_result(&mesh)).map_err(BrepModuleError::from)
        }
        _ => return Ok(None),
    };
    result.map(Some)
}
