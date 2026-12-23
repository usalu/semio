//! 🧲️ Features, intersect, evaluate and topology: the feature, intersection, curve and surface evaluation and topology operators. See [`super`].

use super::*;
use neural_engine::{with_notices, Atom};
use semio_framework_3d_brep_engine::BrepOperation;

// #region 🔖️Features
pub struct Fillet(pub SessionCapture);

impl Operator for Fillet {
    retire_geometry_capture!(0);
    retained_geometry_job!(FilletAll);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let radius = read_channel_number(input, "radius")?;
            let blended = kernel.run_operation_noticed_sync(BrepOperation::Fillet { shape, radius }).map_err(|error| map_kernel_error(&error))?;
            let handle = blended.value.first().ok_or_else(|| EvalError::InvalidInput("the blend produced no result / das Verrunden ergab kein Ergebnis".into()))?;
            Ok(with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &blended.notices))
        })
    }
}


pub struct Chamfer(pub SessionCapture);

impl Operator for Chamfer {
    retire_geometry_capture!(0);
    retained_geometry_job!(ChamferAll);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let distance = read_channel_number(input, "distance")?;
            let blended = kernel.run_operation_noticed_sync(BrepOperation::Chamfer { shape, distance }).map_err(|error| map_kernel_error(&error))?;
            let handle = blended.value.first().ok_or_else(|| EvalError::InvalidInput("the blend produced no result / das Verrunden ergab kein Ergebnis".into()))?;
            Ok(with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &blended.notices))
        })
    }
}

pub struct ChamferAsymmetric(pub SessionCapture);

impl Operator for ChamferAsymmetric {
    retire_geometry_capture!(0);
    geo_operation!(@plan ChamferAsymmetric);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let first = read_channel_number(input, "d1")?;
            let second = read_channel_number(input, "d2")?;
            let blended = kernel.run_operation_noticed_sync(BrepOperation::ChamferAsymmetric { shape, first, second }).map_err(|error| map_kernel_error(&error))?;
            let handle = blended.value.first().ok_or_else(|| EvalError::InvalidInput("the blend produced no result / das Verrunden ergab kein Ergebnis".into()))?;
            Ok(with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &blended.notices))
        })
    }
}

// 🎯️ Selective-edge variants: fillet/chamfer only the given edges instead of the whole solid —
// avoids the full-solid edge-count cost when a user selects just one or a few edges.
pub struct FilletEdges(pub SessionCapture);

impl Operator for FilletEdges {
    retire_geometry_capture!(0);
    retained_geometry_job!(FilletEdges);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let edges = read_geometry_list(input, "edges")?;
            let radius = read_channel_number(input, "radius")?;
            let tangent_chain = input.get("tangentChain").is_some() && flow::authoring::read_boolean(input, "tangentChain")?;
            let blended = kernel.run_operation_noticed_sync(BrepOperation::FilletEdges { shape, edges, radius, tangent_chain, radii: semio_s_spatial_kernel_semio_session::read_number_list_or_empty(input, "radii")? }).map_err(|error| map_kernel_error(&error))?;
            let handle = blended.value.first().ok_or_else(|| EvalError::InvalidInput("the blend produced no result / das Verrunden ergab kein Ergebnis".into()))?;
            Ok(with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &blended.notices))
        })
    }
}

pub struct ChamferEdges(pub SessionCapture);

impl Operator for ChamferEdges {
    retire_geometry_capture!(0);
    retained_geometry_job!(ChamferEdges);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let edges = read_geometry_list(input, "edges")?;
            let distance = read_channel_number(input, "distance")?;
            let tangent_chain = input.get("tangentChain").is_some() && flow::authoring::read_boolean(input, "tangentChain")?;
            let blended = kernel.run_operation_noticed_sync(BrepOperation::ChamferEdges { shape, edges, distance, tangent_chain }).map_err(|error| map_kernel_error(&error))?;
            let handle = blended.value.first().ok_or_else(|| EvalError::InvalidInput("the blend produced no result / das Verrunden ergab kein Ergebnis".into()))?;
            Ok(with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &blended.notices))
        })
    }
}

pub struct ShellMutation(pub SessionCapture);

impl Operator for ShellMutation {
    retire_geometry_capture!(0);
    retained_geometry_job!(Shell);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let thickness = read_channel_number(input, "thickness")?;
            let open_faces = read_geometry_list_or_empty(input, "openFaces")?;
            let adjusted = kernel.run_operation_noticed_sync(BrepOperation::Shell { shape, thickness, open_faces }).map_err(|error| map_kernel_error(&error))?;
            let handle = adjusted.value.first().ok_or_else(|| EvalError::InvalidInput("the operation produced no result / die Operation ergab kein Ergebnis".into()))?;
            Ok(with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &adjusted.notices))
        })
    }
}

pub struct Draft(pub SessionCapture);

impl Operator for Draft {
    retire_geometry_capture!(0);
    retained_geometry_job!(Draft);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let faces = read_geometry_list(input, "faces")?;
            let (pull_direction, neutral_point) = (read_xyz(input, "pullDirection")?, read_xyz(input, "neutralPoint")?);
            let angle = read_channel_number(input, "angle")?;
            let adjusted = kernel.run_operation_noticed_sync(BrepOperation::Draft { shape, faces, pull_direction, neutral_point, angle }).map_err(|error| map_kernel_error(&error))?;
            let handle = adjusted.value.first().ok_or_else(|| EvalError::InvalidInput("the operation produced no result / die Operation ergab kein Ergebnis".into()))?;
            Ok(with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &adjusted.notices))
        })
    }
}

pub struct OffsetSolid(pub SessionCapture);

impl Operator for OffsetSolid {
    retire_geometry_capture!(0);
    retained_geometry_job!(OffsetSolid);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let distance = read_channel_number(input, "distance")?;
            let adjusted = kernel.run_operation_noticed_sync(BrepOperation::OffsetSolid { shape, distance }).map_err(|error| map_kernel_error(&error))?;
            let handle = adjusted.value.first().ok_or_else(|| EvalError::InvalidInput("the operation produced no result / die Operation ergab kein Ergebnis".into()))?;
            Ok(with_notices(channel_output("solid", geometry_dict(kernel, handle)?), &adjusted.notices))
        })
    }
}

pub struct Defeature(pub SessionCapture);

impl Operator for Defeature {
    retire_geometry_capture!(0);
    retained_geometry_job!(Defeature);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let geometry = read_geometry(input, "geometry")?;
            let faces = read_geometry_list(input, "faces")?;
            let handle = kernel.defeature(&geometry, &faces).map_err(|error| map_kernel_error(&error))?;
            Ok(channel_output("solid", geometry_dict(kernel, &handle)?))
        })
    }
}
// #endregion 🔖️Features

// #region 🔖️Intersect
/// 🎯️ A list of typed hit points; hits are unordered contacts and never joined into a wire.
fn hit_list(hits: impl Iterator<Item = Dictionary>) -> Dictionary {
    hits.enumerate().fold(Dictionary::with_schema("list"), |list, (index, hit)| list.insert(index.to_string(), Value::Dictionary(hit)))
}

/// 🍰️ Emits EVERY section face the plane produced, not just the first — a solid with multiple
/// disjoint cross-sections must not lose the rest silently (audit §13.2).
pub struct Section(pub SessionCapture);

impl Operator for Section {
    retire_geometry_capture!(0);
    retained_geometry_job!(Section);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let (faces, adjustment) = kernel.section_fit_sync(&read_geometry(input, "solid")?, read_xyz(input, "planeOrigin")?, read_xyz(input, "planeNormal")?).map_err(|error| map_kernel_error(&error))?;
            let list = geometry_list(kernel, faces)?;
            Ok(with_notices(Dictionary::new().insert("faces", Value::Dictionary(list)), adjustment.map(|adjustment| adjustment.notice()).as_slice()))
        })
    }
}

/// ✂️ Emits BOTH halves the plane produced — the earlier implementation silently discarded the
/// negative half (audit §13.2's exact "continue after failure ... return a copied input" pattern,
/// here a copied-output-minus-half pattern).
pub struct Split(pub SessionCapture);

impl Operator for Split {
    retire_geometry_capture!(0);
    retained_geometry_job!(Split);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let (positive, negative, adjustment) = kernel.split_fit_sync(&read_geometry(input, "solid")?, read_xyz(input, "planeOrigin")?, read_xyz(input, "planeNormal")?).map_err(|error| map_kernel_error(&error))?;
            let sides = Dictionary::new().insert("positive", Value::Dictionary(geometry_dict(kernel, &positive)?)).insert("negative", Value::Dictionary(geometry_dict(kernel, &negative)?));
            Ok(with_notices(sides, adjustment.map(|adjustment| adjustment.notice()).as_slice()))
        })
    }
}

pub struct CurveCurveIntersect(pub SessionCapture);

impl Operator for CurveCurveIntersect {
    retire_geometry_capture!(0);
    retained_geometry_job!(CurveCurve);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let (a, b) = (read_geometry(input, "a")?, read_geometry(input, "b")?);
            let hits = kernel.original_curve_curve_hits(a.as_str(), b.as_str(), read_channel_number(input, "tolerance")?)?;
            Ok(channel_output("points", hit_list(hits.into_iter().flatten().map(|(point, first, second, tangent)| {
                point_dictionary(point)
                    .insert("parameterA", Value::Atom(Atom::Decimal(first)))
                    .insert("parameterB", Value::Atom(Atom::Decimal(second)))
                    .insert("tangent", Value::Atom(Atom::Boolean(tangent)))
            }))))
        })
    }
}

pub struct CurveSurfaceIntersect(pub SessionCapture);

impl Operator for CurveSurfaceIntersect {
    retire_geometry_capture!(0);
    retained_geometry_job!(CurveSurface);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let (curve, surface) = (read_geometry(input, "curve")?, read_geometry(input, "surface")?);
            let hits = kernel.original_curve_plane_hits(curve.as_str(), surface.as_str(), read_channel_number(input, "tolerance")?)?;
            Ok(channel_output("points", hit_list(hits.into_iter().flatten().map(|(point, parameter, u, v)| {
                point_dictionary(point)
                    .insert("parameter", Value::Atom(Atom::Decimal(parameter)))
                    .insert("u", Value::Atom(Atom::Decimal(u)))
                    .insert("v", Value::Atom(Atom::Decimal(v)))
            }))))
        })
    }
}

/// 〰️ Emits EVERY intersection wire (two surfaces can meet along several disjoint curves), not
/// just the first (audit §13.2).
pub struct SurfaceSurfaceIntersect(pub SessionCapture);

impl Operator for SurfaceSurfaceIntersect {
    retire_geometry_capture!(0);
    retained_geometry_job!(SurfaceSurface);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let wires = kernel.surface_surface_intersect(&read_geometry(input, "a")?, &read_geometry(input, "b")?, read_channel_number(input, "tolerance")?).map_err(|error| map_kernel_error(&error))?;
            let list = geometry_list(kernel, wires)?;
            Ok(Dictionary::new().insert("wires", Value::Dictionary(list)))
        })
    }
}
// #endregion 🔖️Intersect

// #region 🔖️Evaluate
pub struct CurvePoint(pub SessionCapture);

impl Operator for CurvePoint {
    retire_geometry_capture!(0);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let curve = read_geometry(input, "curve")?;
            let parameter = read_channel_number(input, "parameter")?;
            let (point, adjustment) = kernel.curve_point(&curve, parameter).map_err(|error| map_kernel_error(&error))?;
            Ok(with_notices(channel_output("point", point_dictionary(point)), adjustment.map(|adjustment| adjustment.notice()).as_slice()))
        })
    }

    retained_geometry_job!(Point);
}

pub struct CurveTangent(pub SessionCapture);

impl Operator for CurveTangent {
    retire_geometry_capture!(0);
    retained_geometry_job!(Tangent);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let curve = read_geometry(input, "curve")?;
            let parameter = read_channel_number(input, "parameter")?;
            let (tangent, adjustment) = kernel.curve_tangent(&curve, parameter).map_err(|error| map_kernel_error(&error))?;
            Ok(with_notices(channel_output("tangent", vector_dictionary(tangent)), adjustment.map(|adjustment| adjustment.notice()).as_slice()))
        })
    }
}

pub struct CurveDomain(pub SessionCapture);

impl Operator for CurveDomain {
    retire_geometry_capture!(0);
    retained_geometry_job!(Domain);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let domain = kernel.curve_domain(&read_geometry(input, "curve")?).map_err(|error| map_kernel_error(&error))?;
            Ok(channel_output("span", number_dictionary(domain_span(domain))))
        })
    }
}

pub struct CurveCurvature(pub SessionCapture);

impl Operator for CurveCurvature {
    retire_geometry_capture!(0);
    retained_geometry_job!(Curvature);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let curve = read_geometry(input, "curve")?;
            let (result, adjustment) = kernel.curve_curvature(&curve, read_channel_number(input, "parameter")?).map_err(|error| map_kernel_error(&error))?;
            Ok(with_notices(channel_output("curvature", number_dictionary(result)), adjustment.map(|adjustment| adjustment.notice()).as_slice()))
        })
    }
}

pub struct SurfacePoint(pub SessionCapture);

impl Operator for SurfacePoint {
    retire_geometry_capture!(0);
    retained_geometry_job!(SurfacePoint);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let surface = read_geometry(input, "surface")?;
            let (result, adjustment) = kernel.surface_point(&surface, read_channel_number(input, "u")?, read_channel_number(input, "v")?).map_err(|error| map_kernel_error(&error))?;
            Ok(with_notices(channel_output("point", point_dictionary(result)), adjustment.map(|adjustment| adjustment.notice()).as_slice()))
        })
    }
}

pub struct SurfaceNormal(pub SessionCapture);

impl Operator for SurfaceNormal {
    retire_geometry_capture!(0);
    retained_geometry_job!(SurfaceNormal);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let surface = read_geometry(input, "surface")?;
            let (result, adjustment) = kernel.surface_normal(&surface, read_channel_number(input, "u")?, read_channel_number(input, "v")?).map_err(|error| map_kernel_error(&error))?;
            Ok(with_notices(channel_output("normal", vector_dictionary(result)), adjustment.map(|adjustment| adjustment.notice()).as_slice()))
        })
    }
}

/// 🎯️ Certified nearest parameter on a curve — `curve_closest_parameter` exposes the achieved
/// `distance` alongside the point/parameter so callers can tell a converged fit from a coarse one,
/// per audit §13.2 ("achieved tolerance/error" is part of an operation's honest result).
pub struct CurveClosestParameter(pub SessionCapture);

impl Operator for CurveClosestParameter {
    retire_geometry_capture!(0);
    retained_geometry_job!(CurveClosestParameter);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let (parameter, point, distance) = kernel.curve_closest_parameter(&read_geometry(input, "curve")?, read_xyz(input, "point")?).map_err(|error| map_kernel_error(&error))?;
            Ok(Dictionary::new().insert("parameter", Value::Dictionary(number_dictionary(parameter))).insert("pointOut", Value::Dictionary(point_dictionary(point))).insert("distance", Value::Dictionary(number_dictionary(distance))))
        })
    }
}

/// 🎯️ Certified nearest `(u, v)` on a surface — see [`CurveClosestParameter`]'s docstring.
pub struct SurfaceClosestUv(pub SessionCapture);

impl Operator for SurfaceClosestUv {
    retire_geometry_capture!(0);
    retained_geometry_job!(SurfaceClosestUv);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let (u, v, point, distance) = kernel.surface_closest_uv(&read_geometry(input, "surface")?, read_xyz(input, "point")?).map_err(|error| map_kernel_error(&error))?;
            Ok(Dictionary::new()
                .insert("u", Value::Dictionary(number_dictionary(u)))
                .insert("v", Value::Dictionary(number_dictionary(v)))
                .insert("pointOut", Value::Dictionary(point_dictionary(point)))
                .insert("distance", Value::Dictionary(number_dictionary(distance))))
        })
    }
}
// #endregion 🔖️Evaluate

// #region 🔖️Topology
/// 🐚️ The solid's shells as independent geometry handles — `solid_shells` never silently fuses
/// or drops inner voids/cavities, one output entry per shell.
pub struct SolidShells(pub SessionCapture);

impl Operator for SolidShells {
    retire_geometry_capture!(0);
    retained_geometry_job!(Shells);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let shells = kernel.solid_shells(&read_geometry(input, "solid")?).map_err(|error| map_kernel_error(&error))?;
            let list = geometry_list(kernel, shells)?;
            Ok(Dictionary::new().insert("shells", Value::Dictionary(list)))
        })
    }
}

pub struct CompoundOf(pub SessionCapture);

impl Operator for CompoundOf {
    retire_geometry_capture!(0);
    retained_geometry_job!(Compound);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let solids = read_geometry_list(input, "solids")?;
            let handle = kernel.compound(&solids).map_err(|error| map_kernel_error(&error))?;
            Ok(channel_output("compound", geometry_dict(kernel, &handle)?))
        })
    }
}

/// 💥️ Inverse of [`CompoundOf`] — every member solid as its own handle, none silently merged.
pub struct Explode(pub SessionCapture);

impl Operator for Explode {
    retire_geometry_capture!(0);
    retained_geometry_job!(Explode);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let solids = kernel.explode(&read_geometry(input, "compound")?).map_err(|error| map_kernel_error(&error))?;
            let list = geometry_list(kernel, solids)?;
            Ok(Dictionary::new().insert("solids", Value::Dictionary(list)))
        })
    }
}

/// 🏷️ The handle's persistent label as exact decimal text across the native and browser boundary.
pub struct GeometryLabel(pub SessionCapture);

impl Operator for GeometryLabel {
    retire_geometry_capture!(0);
    retained_geometry_job!(Label);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let handle = read_geometry(input, "geometry")?;
            let label = kernel.label(&handle).ok_or_else(|| EvalError::InvalidInput(format!("geometry {} carries no persistent label", handle.as_str())))?;
            Ok(channel_output("label", text_dictionary(label.to_string())))
        })
    }
}
// #endregion 🔖️Topology

// 🎯️ Every selected edge is blended or the request is refused — the operator never picks an edge itself.
geo_operation!(FilletVariableSelected, "solid", |k, i| k.fillet_variable_sync(&read_geometry(i, "geometry")?, &read_geometry_list(i, "edges")?, read_channel_number(i, "radiusStart")?, read_channel_number(i, "radiusEnd")?));

/// 🧊️ The brep deconstruct node: the topology of one geometry as typed outputs.
pub struct RetainedBrepDeconstruct(pub SessionCapture);

impl Operator for RetainedBrepDeconstruct {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> { deconstruct_geometry(&self.0, input) }
    retained_geometry_job!(Deconstruct);
    retire_geometry_capture!(0);
}
