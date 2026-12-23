//! 📏️ Measure, utilities and io: the measure and utility operators and the step, stl, obj and dwg export and import operators. See [`super`].

use super::*;
use neural_engine::with_notices;

// #region 🔖️Measure
pub struct Volume(pub SessionCapture);

impl Operator for Volume {
    retire_geometry_capture!(0);
    retained_geometry_job!(Volume);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let volume = kernel.volume(&shape).map_err(|error| map_kernel_error(&error))?;
            let notices = kernel.measure_notices_sync(&shape).map_err(|error| map_kernel_error(&error))?;
            Ok(with_notices(channel_output("volume", number_dictionary(volume)), &notices))
        })
    }
}

num_operation!(Area, "area", |k, i| k.area(&read_geometry(i, "geometry")?), Area);

pub struct Length(pub SessionCapture);

impl Operator for Length {
    retire_geometry_capture!(0);
    retained_geometry_job!(Length);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let length = kernel.length(&shape).map_err(|error| map_kernel_error(&error))?;
            Ok(channel_output("length", number_dictionary(length)))
        })
    }
}

pub struct MassProperties(pub SessionCapture);

impl Operator for MassProperties {
    geo_operation!(@plan MassProperties);
    retire_geometry_capture!(0);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let measured = kernel.mass_properties(&shape).map_err(|error| map_kernel_error(&error))?;
            let notices = kernel.measure_notices_sync(&shape).map_err(|error| map_kernel_error(&error))?;
            let inertia = measured.inertia;
            let numbers = [
                ("volume", measured.volume), ("area", measured.area),
                ("ixx", inertia[0][0]), ("iyy", inertia[1][1]), ("izz", inertia[2][2]),
                ("ixy", inertia[0][1]), ("ixz", inertia[0][2]), ("iyz", inertia[1][2]),
                ("errorEstimate", measured.error_estimate),
            ];
            let measures = numbers.into_iter().fold(
                Dictionary::new().insert("centroid", Value::Dictionary(point_dictionary(measured.centroid))),
                |result, (port, value)| result.insert(port, Value::Dictionary(number_dictionary(value))),
            );
            Ok(with_notices(measures, &notices))
        })
    }
}

pub struct CenterOfMass(pub SessionCapture);

impl Operator for CenterOfMass {
    retire_geometry_capture!(0);
    retained_geometry_job!(CenterOfMass);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let shape = read_geometry(input, "geometry")?;
            let center = kernel.center_of_mass(&shape).map_err(|error| map_kernel_error(&error))?;
            let notices = kernel.measure_notices_sync(&shape).map_err(|error| map_kernel_error(&error))?;
            Ok(with_notices(channel_output("center", point_dictionary(center)), &notices))
        })
    }
}

geo_operation!(BoundingBox, "box", |k, i| k.bounding_box(&read_geometry(i, "geometry")?), BoundingBox);

num_operation!(Distance, "distance", |k, i| k.distance(&read_geometry(i, "a")?, &read_geometry(i, "b")?), Distance);

pub struct ClosestPoint(pub SessionCapture);

impl Operator for ClosestPoint {
    retire_geometry_capture!(0);
    retained_geometry_job!(ClosestPoint);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let result = kernel.closest_point(&read_geometry(input, "geometry")?, read_xyz(input, "point")?).map_err(|error| map_kernel_error(&error))?;
            Ok(channel_output("pointOut", point_dictionary(result.point)))
        })
    }
}

pub struct ClassifyPoint(pub SessionCapture);

impl Operator for ClassifyPoint {
    retire_geometry_capture!(0);
    retained_geometry_job!(ClassifyPoint);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel_read(|kernel| {
            let classification = kernel.classify_point(&read_geometry(input, "solid")?, read_xyz(input, "point")?).map_err(|error| map_kernel_error(&error))?;
            Ok(channel_output("classification", number_dictionary(classify_number(classification))))
        })
    }
}

text_operation!(Validate, "report", |k, i| k.validate(&read_geometry(i, "geometry")?), Validate);
// #endregion 🔖️Measure

// #region 🔖️Utilities
geo_operation!(Vertex, "vertex", |k, i| k.vertex(read_xyz(i, "point")?), Vertex);

pub struct FaceFromWire(pub SessionCapture);

impl Operator for FaceFromWire {
    retire_geometry_capture!(0);
    retained_geometry_job!(ConicFace);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let profile = read_geometry(input, "wire")?;
            let face = kernel.face_from_wire(&profile).map_err(|error| map_kernel_error(&error))?;
            Ok(channel_output("face", geometry_dict(kernel, &face)?))
        })
    }
}

pub struct SewFaces(pub SessionCapture);

impl Operator for SewFaces {
    retire_geometry_capture!(0);
    retained_geometry_job!(Sew);

    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        self.0.with_kernel(|kernel| {
            let faces = read_geometry_list(input, "faces")?;
            let tolerance = read_channel_number(input, "tolerance")?;
            let handle = kernel.sew_faces(&faces, tolerance).map_err(|error| map_kernel_error(&error))?;
            Ok(channel_output("solid", geometry_dict(kernel, &handle)?))
        })
    }
}

geo_operation!(HealSolid, "solid", |k, i| k.heal_solid(&read_geometry(i, "geometry")?, read_channel_number(i, "tolerance")?), Heal);

geo_operation!(ConvertToNurbs, "geometryOut", |k, i| k.convert_to_nurbs(&read_geometry(i, "geometry")?), ConvertToNurbs);
// #endregion 🔖️Utilities

// #region 🔖️IO
pub struct ExportStep(pub SessionCapture);

impl Operator for ExportStep {
    retained_geometry_job!(ExportStep);
            retire_geometry_capture!(0);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        direct_route::evaluate_staged("ExportStep", &self.0, input)
    }
}

pub struct ExportStl(pub SessionCapture);

impl Operator for ExportStl {
    retained_geometry_job!(ExportStl);
    retire_geometry_capture!(0);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        direct_route::evaluate_staged("ExportStl", &self.0, input)
    }
}

pub struct ExportObj(pub SessionCapture);

impl Operator for ExportObj {
    retained_geometry_job!(ExportObj);
    retire_geometry_capture!(0);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        direct_route::evaluate_staged("ExportObj", &self.0, input)
    }
}

pub struct ImportStep(pub SessionCapture);

impl Operator for ImportStep {
    retained_geometry_job!(ImportStep);
            retire_geometry_capture!(0);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        direct_route::evaluate_staged("ImportStep", &self.0, input)
    }
}

pub struct ImportStl(pub SessionCapture);

impl Operator for ImportStl {
    retained_geometry_job!(ImportStl);
    retire_geometry_capture!(0);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        direct_route::evaluate_staged("ImportStl", &self.0, input)
    }
}

pub struct ImportObj(pub SessionCapture);

impl Operator for ImportObj {
    retained_geometry_job!(ImportObj);
    retire_geometry_capture!(0);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        direct_route::evaluate_staged("ImportObj", &self.0, input)
    }
}

pub struct ExportDwg(pub SessionCapture);

impl Operator for ExportDwg {
    geo_operation!(@plan ExportDwg);
    retire_geometry_capture!(0);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        direct_route::evaluate_staged("ExportDwg", &self.0, input)
    }
}

pub struct ImportDwg(pub SessionCapture);

impl Operator for ImportDwg {
    geo_operation!(@plan ImportDwg);
    retire_geometry_capture!(0);
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        direct_route::evaluate_staged("ImportDwg", &self.0, input)
    }
}
// #endregion 🔖️IO
