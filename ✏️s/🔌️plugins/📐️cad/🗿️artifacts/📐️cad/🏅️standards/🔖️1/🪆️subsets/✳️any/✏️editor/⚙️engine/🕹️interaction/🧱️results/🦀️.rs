//! 🧱️ What a topology-editing commit answers: objects created and objects consumed, where a created object either
//! persists as a parametric primitive (placement plus extent) or carries the exact owned topology it was computed as.
//! @see [`super::CommitOutcome::Replace`]

use super::{CommitRefusal, RefusalReason};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::{body_from_snapshot, snapshot_from_body};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use std::collections::HashSet;

/// 🆕️ One created object; `geometry` is the owned topology a derived solid or sheet persists as, absent for a primitive.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatedObject {
    pub object: CadObject,
    pub geometry: Option<SemioBrepSnapshot>,
    pub attributes: Vec<(String, semio_framework_value::DslValue)>,
}

/// 🔁️ A committed edit: the objects it created and the objects it consumed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Replacement {
    pub created: Vec<CreatedObject>,
    pub consumed: Vec<String>,
    pub copies: Vec<Copied>,
}

/// 🧬️ A created object that repeats a standing one and so takes its domain attributes along; a reflected copy is no longer
/// the parametric primitive its source's parameters describe.
#[derive(Clone, Debug, PartialEq)]
pub struct Copied {
    pub id: String,
    pub source: String,
    pub reflected: bool,
}

impl Replacement {
    pub fn new(created: Vec<CreatedObject>, consumed: Vec<String>) -> Self {
        Self { created, consumed, copies: Vec::new() }
    }
}

/// 📦️ The axis-aligned bounds of a kernel shape, `(min, max)`, from its exact geometry: closed form for lines, conics,
/// spheres, cylinders, cones and tori, refined for spline curves; only spline surfaces are tessellated, relative to
/// their size.
pub fn shape_bounds(kernel: &Brep, shape: &GeometryHandle) -> Result<([f64; 3], [f64; 3]), CommitRefusal> {
    let bounds = kernel.bounds_sync(shape).map_err(|_| RefusalReason::EmptyShape)?;
    Ok((bounds.min, bounds.max))
}

/// 🧊️ The exact topology of `shapes` alone; everything else the kernel holds is discarded.
pub fn topology_of(kernel: &mut Brep, shapes: &[GeometryHandle]) -> SemioBrepSnapshot {
    kernel.retain(&shapes.iter().map(|shape| shape.0.clone()).collect::<HashSet<_>>());
    snapshot_from_body(kernel.representation())
}

/// ⚓️ [`local_results`] of shapes computed in the world: each object stands at the low corner of its bounds with its
/// topology about that corner, so that origin and extent read true in bounds, selections, snapping and the inspection panel.
pub fn derived_results(kernel: &mut Brep, shapes: &[GeometryHandle], typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Vec<CreatedObject>, CommitRefusal> {
    let lows = shapes.iter().map(|shape| shape_bounds(kernel, shape).map(|bounds| bounds.0)).collect::<Result<Vec<_>, _>>()?;
    let mut created = local_results(kernel, shapes, typology, name, next_id)?;
    for (created, low) in created.iter_mut().zip(lows) {
        anchor(created, low)?;
    }
    Ok(created)
}

/// ⚓️ Moves the topology of `created` so that `low` is its own zero, and the object to `low`.
fn anchor(created: &mut CreatedObject, low: [f64; 3]) -> Result<(), CommitRefusal> {
    let Some(geometry) = created.geometry.as_ref().filter(|_| low.iter().any(|side| side.abs() > 1e-9)) else { return Ok(()) };
    let mut kernel = Brep::new();
    let shapes = kernel.merge_representation(body_from_snapshot(geometry).map_err(|error| RefusalReason::Kernel.of(format!("{error:?}")))?);
    let moved = shapes.iter().map(|shape| kernel.translate(shape, low.map(|side| -side))).collect::<Result<Vec<_>, _>>()?;
    created.geometry = Some(topology_of(&mut kernel, &moved));
    created.object.origin = low;
    Ok(())
}

/// 🧊️ `shapes`, given in the frame of the object they belong to, as derived objects of `typology` at that frame's zero: one
/// object each, every one persisting the exact topology of its own shape (a result set is first compacted to its live
/// handles, then split into per-shape snapshots).
pub fn local_results(kernel: &mut Brep, shapes: &[GeometryHandle], typology: &str, name: &CadObjectName, next_id: &impl Fn(&str) -> String) -> Result<Vec<CreatedObject>, CommitRefusal> {
    let bounds = shapes.iter().map(|shape| shape_bounds(kernel, shape)).collect::<Result<Vec<_>, _>>()?;
    let centers: Vec<Option<[f64; 3]>> = shapes.iter().map(|shape| if shapes.len() > 1 { kernel.center_of_mass(shape).ok() } else { None }).collect();
    kernel.retain(&shapes.iter().map(|shape| shape.0.clone()).collect::<HashSet<_>>());
    let combined = snapshot_from_body(kernel.representation());
    let geometries: Vec<SemioBrepSnapshot> = if shapes.len() == 1 { vec![combined] } else { (0..shapes.len()).map(|index| isolate(&combined, centers[index], index)).collect::<Result<_, _>>()? };
    Ok(shapes
        .iter()
        .zip(geometries)
        .zip(bounds)
        .enumerate()
        .map(|(index, ((_, geometry), (min, max)))| CreatedObject {
            object: CadObject {
                id: next_id("object"),
                label: if shapes.len() == 1 { name.clone() } else { name.with_part(u32::try_from(index + 1).unwrap_or(u32::MAX)) },
                typology: typology.into(),
                visible: true,
                locked: false,
                origin: [0.0; 3],
                orientation: Some([0.0, 0.0, 0.0, 1.0]),
                scale: None,
                mesh_url: None,
                extent: Some([max[0] - min[0], max[1] - min[1], max[2] - min[2]]),
                solid_handle: None,
                primitives: Vec::new(),
                styling: Default::default(),
            },
            geometry: Some(geometry),
            attributes: Vec::new(),
        })
        .collect())
}

/// 🪓️ The snapshot of the one solid of `combined` whose centre of mass is `center` (else the `index`-th solid).
fn isolate(combined: &SemioBrepSnapshot, center: Option<[f64; 3]>, index: usize) -> Result<SemioBrepSnapshot, CommitRefusal> {
    let mut kernel = Brep::new();
    let solids = kernel.merge_representation(body_from_snapshot(combined).map_err(|error| RefusalReason::Kernel.of(format!("{error:?}")))?);
    let distance = |solid: &GeometryHandle| match (center, kernel.center_of_mass(solid).ok()) {
        (Some(wanted), Some(found)) => (0..3).map(|axis| (wanted[axis] - found[axis]).powi(2)).sum::<f64>(),
        _ => f64::INFINITY,
    };
    let best = solids.iter().enumerate().map(|(position, solid)| (position, distance(solid))).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|(_, d)| d.is_finite()).map_or(index, |(position, _)| position);
    let keep = solids.get(best).ok_or(RefusalReason::LostSolid)?.clone();
    kernel.retain(&HashSet::from([keep.0]));
    Ok(snapshot_from_body(kernel.representation()))
}
