//! 🔺️ lowpoly -> las
//!
//! Real LAS 1.x export through `io::encode_las`: every world-space mesh vertex becomes one point
//! record.
//!
//! 🔖 `IoFidelity::Lossy`: a point cloud of the vertices — faces, objects and paint do not survive,
//! so there is no las import.
use crate::scene::{export_objects, text_error, ExportOptions, UpAxis};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_las::standards::v1_0::subsets::any::io::encode_las;
use semio_s_artifact_stdio_las::schema::snapshot::{LasHeader, LasPoint};
use semio_s_artifact_stdio_las::LasSnapshot;

pub fn serialize(snapshot: &LowpolySnapshot) -> Result<LasSnapshot, semio_framework_diagnostic::TextError> {
    let mut points = Vec::new();
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for part in export_objects(snapshot, &ExportOptions { apply_transforms: true, up_axis: UpAxis::Z, ..Default::default() }).map_err(text_error)? {
        for p in &part.positions {
            let p = p.map(f64::from);
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
            points.push(LasPoint {
                x: p[0],
                y: p[1],
                z: p[2],
                intensity: 0,
                return_number: 1,
                number_of_returns: 1,
                scan_direction_flag: false,
                edge_of_flight_line: false,
                classification: 0,
                scan_angle_rank: 0,
                user_data: 0,
                point_source_id: 0,
                gps_time: None,
                rgb: None,
            });
        }
    }
    if min[0].is_infinite() {
        min = [0.0; 3];
        max = [0.0; 3];
    }
    let mut header = LasHeader::default();
    header.system_identifier = "semio.lowpoly".into();
    header.generating_software = "semio.lowpoly".into();
    header.min_x = min[0];
    header.min_y = min[1];
    header.min_z = min[2];
    header.max_x = max[0];
    header.max_y = max[1];
    header.max_z = max[2];
    header.number_of_point_records = points.len() as u32;
    Ok(LasSnapshot {
        header,
        points,
        ..Default::default()
    })
}

pub fn serialize_bytes(snapshot: &LowpolySnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    encode_las(&serialize(snapshot)?).map_err(|e| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e, semio_framework_diagnostic::TextSpan::at(1, 1)))
}
