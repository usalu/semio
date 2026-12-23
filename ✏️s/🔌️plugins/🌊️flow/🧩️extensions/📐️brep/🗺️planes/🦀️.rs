//! 🗺️ Planes as values: a right-handed frame of origin, x axis, y axis and normal, the operators that build and move
//! frames, primitives placed on a frame and the alignment of geometry from one frame to another.

use crate::staged::{once, triple, typed, Ledger, Stages};
use neural_engine::{Dictionary, EvalError};
use flow::authoring::read_number;
use semio_framework_3d_brep_analysis::SurfaceKind;
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_framework_3d_brep_vector::matrix::{Frame3, Mat3, Quat};
use semio_framework_3d_brep_vector::{Pnt3, Vec3};
use semio_framework_value::DslValue;
use semio_s_spatial_kernel_semio_session::{map_kernel_error, read_geometry, read_xyz, read_xyz_dict};

const ALIGNED: f64 = 1e-12;

fn invalid(message: &str) -> EvalError {
    EvalError::InvalidInput(message.into())
}

/// 🧭️ The world XY frame.
pub fn world() -> Frame3 {
    Frame3::WORLD
}

/// 📐️ The frame of a normal, with its x axis as close to the world x axis (else y axis) as the normal allows.
pub fn frame_from_normal(origin: Pnt3, normal: Vec3) -> Result<Frame3, EvalError> {
    let unit = normal.normalized().ok_or_else(|| invalid("the normal must not be zero"))?;
    let hint = if unit.dot(Vec3::X).abs() < 0.9 { Vec3::X } else { Vec3::Y };
    Frame3::from_x_z(origin, hint, unit).ok_or_else(|| invalid("the normal does not define a plane"))
}

fn point(input: &Dictionary, key: &str) -> Result<Pnt3, EvalError> {
    Ok(Pnt3::from_array(read_xyz(input, key)?))
}

fn vector(input: &Dictionary, key: &str) -> Result<Vec3, EvalError> {
    Ok(Vec3::from_array(read_xyz(input, key)?))
}

/// 📥️ Reads a plane value.
pub fn read_frame(input: &Dictionary, key: &str) -> Result<Frame3, EvalError> {
    let plane = input.get(key).and_then(|value| value.as_dictionary()).ok_or_else(|| EvalError::MissingInput(key.into()))?;
    let member = |name: &str| -> Result<[f64; 3], EvalError> {
        let label = format!("{key}.{name}");
        read_xyz_dict(plane.get(name).and_then(|value| value.as_dictionary()).ok_or_else(|| EvalError::MissingInput(label.clone()))?, &label)
    };
    Frame3::from_x_z(Pnt3::from_array(member("origin")?), Vec3::from_array(member("xAxis")?), Vec3::from_array(member("normal")?)).ok_or_else(|| invalid("the plane axes must be independent and not zero"))
}

/// 📤️ Builds a plane value.
pub fn frame_value(frame: &Frame3) -> Result<DslValue, EvalError> {
    Ok(typed(
        "plane",
        [("origin", triple("point", frame.origin.to_array())?), ("xAxis", triple("vector", frame.x.to_array())?), ("yAxis", triple("vector", frame.y.to_array())?), ("normal", triple("vector", frame.z.to_array())?)],
    ))
}

/// 🚚️ Moves a shape so that the `from` frame lands on the `to` frame and answers a new handle.
pub fn align(kernel: &mut Brep, ledger: &mut Ledger, shape: &GeometryHandle, from: &Frame3, to: &Frame3) -> Result<GeometryHandle, EvalError> {
    let rotation = Mat3::from_columns(to.x, to.y, to.z).mul(&Mat3::from_columns(from.x, from.y, from.z).transpose());
    let turn = Quat::from_mat3(&rotation);
    let axis = Vec3::new(turn.x, turn.y, turn.z);
    let angle = 2.0 * axis.norm().atan2(turn.w);
    let offset = to.origin - from.origin;
    let mut current = None;
    if axis.norm() > ALIGNED {
        current = Some(kernel.rotate_about(shape, from.origin.to_array(), axis.to_array(), angle).map_err(|error| map_kernel_error(&error))?);
    }
    if offset.norm() > ALIGNED {
        let source = match current.take() {
            Some(rotated) => ledger.scratch(rotated),
            None => shape.clone(),
        };
        current = Some(kernel.translate(&source, offset.to_array()).map_err(|error| map_kernel_error(&error))?);
    }
    match current {
        Some(moved) => Ok(moved),
        None => kernel.copy_shape(shape).map_err(|error| map_kernel_error(&error)),
    }
}

fn plane_output(frame: Frame3) -> Box<dyn Stages> {
    once(move |_, _| Ok(crate::staged::object([("plane", frame_value(&frame)?)])))
}

/// 🗺️ A plane from an origin, a normal and an optional x direction; a zero x direction is chosen automatically.
pub fn construct(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let (origin, normal, x) = (point(input, "origin")?, vector(input, "normal")?, vector(input, "xAxis")?);
    let frame = if x.norm() <= ALIGNED { frame_from_normal(origin, normal)? } else { Frame3::from_x_z(origin, x, normal).ok_or_else(|| invalid("the x axis must not be zero or parallel to the normal"))? };
    Ok(plane_output(frame))
}

/// 🔺️ The plane through three points with the origin at the first and the x axis towards the second.
pub fn from_points(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let (a, b, c) = (point(input, "a")?, point(input, "b")?, point(input, "c")?);
    let (u, v) = (b - a, c - a);
    let normal = u.cross(v);
    if normal.norm() <= ALIGNED * u.norm().max(1.0) * v.norm().max(1.0) {
        return Err(invalid("the three points must not lie on one line"));
    }
    Ok(plane_output(Frame3::from_x_z(a, u, normal).ok_or_else(|| invalid("the three points do not define a plane"))?))
}

/// ↥️ The plane moved along its normal.
pub fn offset(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let mut frame = read_frame(input, "plane")?;
    let distance = read_number(input, "distance")?;
    frame.origin = frame.origin + frame.z * distance;
    Ok(plane_output(frame))
}

/// 🔃️ The plane turned about an axis through its origin; the axis is given in plane coordinates.
pub fn rotate(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let frame = read_frame(input, "plane")?;
    let axis = vector(input, "axis")?;
    let angle = read_number(input, "angle")?;
    let axis = frame.to_world_vector(axis).normalized().ok_or_else(|| invalid("the rotation axis must not be zero"))?;
    let turn = Quat::from_axis_angle(axis, angle);
    Ok(plane_output(Frame3 { origin: frame.origin, x: turn.rotate(frame.x), y: turn.rotate(frame.y), z: turn.rotate(frame.z) }))
}

/// 🧩️ The origin and the three axes of a plane.
pub fn deconstruct(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let frame = read_frame(input, "plane")?;
    Ok(once(move |_, _| {
        Ok(crate::staged::object([
            ("origin", triple("point", frame.origin.to_array())?),
            ("xAxis", triple("vector", frame.x.to_array())?),
            ("yAxis", triple("vector", frame.y.to_array())?),
            ("normal", triple("vector", frame.z.to_array())?),
        ]))
    }))
}

/// ⬜️ The plane of a planar face: origin at its centroid, normal outward.
pub fn from_face(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let face = read_geometry(input, "face")?;
    Ok(once(move |kernel, _| {
        let rows = kernel.face_table_sync(&face, 1e-4).map_err(|error| map_kernel_error(&error))?;
        let [row] = rows.as_slice() else { return Err(invalid("the input must be exactly one face")) };
        if row.surface_kind != SurfaceKind::Plane {
            return Err(invalid("the face is not planar"));
        }
        let normal = row.normal.ok_or_else(|| invalid("the face has no normal"))?;
        let frame = frame_from_normal(Pnt3::from_array(row.centroid), Vec3::from_array(normal))?;
        Ok(crate::staged::object([("plane", frame_value(&frame)?)]))
    }))
}

fn placed(frame: Frame3, create: impl FnOnce(&mut Brep) -> Result<GeometryHandle, semio_framework_3d_brep_engine::BrepError> + Send + 'static) -> Box<dyn Stages> {
    once(move |kernel, ledger| {
        let primitive = ledger.scratch(create(kernel).map_err(|error| map_kernel_error(&error))?);
        let moved = align(kernel, ledger, &primitive, &world(), &frame)?;
        Ok(crate::staged::object([("solid", ledger.publish(kernel, moved)?)]))
    })
}

/// 📦️ A box with its first corner at the plane origin.
pub fn box_on_plane(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let frame = read_frame(input, "plane")?;
    let (width, depth, height) = (read_number(input, "width")?, read_number(input, "depth")?, read_number(input, "height")?);
    Ok(placed(frame, move |kernel| kernel.box_prim(width, depth, height)))
}

/// 🛢️ A cylinder standing on the plane, centred at its origin.
pub fn cylinder_on_plane(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let frame = read_frame(input, "plane")?;
    let (radius, height) = (read_number(input, "radius")?, read_number(input, "height")?);
    Ok(placed(frame, move |kernel| kernel.cylinder_prim(radius, height)))
}

/// ⚽️ A sphere centred at the plane origin with its poles on the plane normal.
pub fn sphere_on_plane(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let frame = read_frame(input, "plane")?;
    let radius = read_number(input, "radius")?;
    Ok(placed(frame, move |kernel| kernel.sphere_prim(radius)))
}

/// 🍦️ A cone standing on the plane with its apex along the normal.
pub fn cone_on_plane(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let frame = read_frame(input, "plane")?;
    let (radius, height) = (read_number(input, "radius")?, read_number(input, "height")?);
    Ok(placed(frame, move |kernel| kernel.cone_prim(radius, height)))
}

/// 🍩️ A torus lying in the plane, centred at its origin.
pub fn torus_on_plane(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let frame = read_frame(input, "plane")?;
    let (major, minor) = (read_number(input, "major")?, read_number(input, "minor")?);
    Ok(placed(frame, move |kernel| kernel.torus_prim(major, minor)))
}

/// 🧲️ Geometry moved so that its frame `from` lands on the frame `to`.
pub fn orient(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let geometry = read_geometry(input, "geometry")?;
    let (from, to) = (read_frame(input, "from")?, read_frame(input, "to")?);
    Ok(once(move |kernel, ledger| {
        let moved = align(kernel, ledger, &geometry, &from, &to)?;
        Ok(crate::staged::object([("result", ledger.publish(kernel, moved)?)]))
    }))
}
