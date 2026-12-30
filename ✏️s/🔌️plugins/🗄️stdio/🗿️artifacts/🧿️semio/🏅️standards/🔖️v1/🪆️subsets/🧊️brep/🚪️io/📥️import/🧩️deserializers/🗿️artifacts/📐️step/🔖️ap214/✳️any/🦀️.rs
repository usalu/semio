//! 📥️ Deserialize `s.stdio.semio/v1/brep` from `s.stdio.step/ap214/✳️any` — a genuine walk of
//! STEP's generic Part-21 entity graph (`VERTEX_POINT`/`EDGE_CURVE`/`ORIENTED_EDGE`/`EDGE_LOOP`/
//! `FACE_BOUND`/`FACE_OUTER_BOUND`/`ADVANCED_FACE`/`CLOSED_SHELL`/`OPEN_SHELL`/
//! `MANIFOLD_SOLID_BREP`/`BREP_WITH_VOIDS`), not a reshape. Unlike step's own
//! `⚙️engine/🧱️brep::analyze_brep_mesh` (which only understands planar faces bounded by
//! straight-line polygons and discards edges/loops as first-class entities, folding them into
//! flat index lists), this walk preserves every vertex/edge/loop/face/shell/solid as its own
//! id-keyed entity and resolves the full AP214 curve/surface vocabulary `BrepCurve`/`BrepSurface`
//! cover (`LINE`/`CIRCLE`/`ELLIPSE`/`B_SPLINE_CURVE_WITH_KNOTS` and `PLANE`/
//! `CYLINDRICAL_SURFACE`/`CONICAL_SURFACE`/`SPHERICAL_SURFACE`/`TOROIDAL_SURFACE`/
//! `B_SPLINE_SURFACE_WITH_KNOTS`, both with optional `RATIONAL_B_SPLINE_*` weight fragments per
//! ISO 10303-42). Zero codec reimplementation: bytes were already turned into the generic
//! `StepEntity` graph by step's own Part-21 tokenizer (`semio_s_artifact_stdio_contract::part21::parse_part21` via
//! `StepSnapshot`'s `ArtifactDsl`/`ArtifactPack` impls) — this file only maps typed snapshot to
//! typed snapshot.
//!
//! Honest boundaries (never silently fabricated — see the mirror `📤️export` leaf for the same
//! list from the other direction):
//! - An edge/face whose underlying curve/surface entity is outside the vocabulary above (e.g.
//!   `SURFACE_OF_REVOLUTION`, `OFFSET_CURVE_3D`, `RECTANGULAR_TRIMMED_SURFACE`) fails the WHOLE
//!   conversion with a descriptive `PackError`, never a guessed/defaulted shape.
//! - `EDGE_CURVE.same_sense` is not modeled. Only `.T.` is admitted; `.F.` and invalid senses
//!   fail conversion because the typed edge cannot preserve the reversed curve sense.
//! - `AXIS2_PLACEMENT_3D.ref_direction` (the local X axis / in-plane rotation) is not modeled —
//!   `BrepCurve::Circle`/`Ellipse`/`BrepSurface::Cylinder`/`Cone`/`Torus` only carry `axis` (the
//!   placement's Z direction) plus radii, so a re-exported entity is re-oriented to a canonical
//!   `ref_direction`. The supporting plane/axis and every radius are exact; only the in-plane
//!   rotation around that axis is lost — this is the honest, documented STEP↔semio impedance
//!   mismatch (semio's `BrepSurface`/`BrepCurve` model rotation-invariant primitives).
//! - `BrepShellFace.orientation` and any per-shell orientation have no STEP counterpart in
//!   `CLOSED_SHELL`/`OPEN_SHELL` (shell membership there is an unordered face-ref set; face
//!   orientation is carried entirely by `ADVANCED_FACE.same_sense`, already captured as
//!   `BrepFace.orientation`) — always imported as `true`.

use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use std::collections::HashMap;

use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::{BrepCurve, BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell, BrepSurface, BrepVertex, SemioBrepSnapshot, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepEntity;
use semio_s_artifact_stdio_step::StepSnapshot;
use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepValue;

//#region 🔖️ValueAccess
/// 🔎️ True if `e`'s primary type OR any of its complex-instance fragments match `name`
/// (case-insensitively, matching Part-21 keyword casing conventions).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn has_type(e: &StepEntity, name: &str) -> bool {
    e.name.eq_ignore_ascii_case(name) || e.complex.iter().any(|c| c.name.eq_ignore_ascii_case(name))
}
/// 🔎️ The argument list of the fragment named `name` on `e` (primary or complex), if present.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn args_for_type<'a>(e: &'a StepEntity, name: &str) -> Option<&'a [StepValue]> {
    if e.name.eq_ignore_ascii_case(name) {
        return Some(&e.args);
    }
    e.complex.iter().find(|c| c.name.eq_ignore_ascii_case(name)).map(|c| c.args.as_slice())
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn as_real(v: &StepValue) -> Option<f64> {
    match v {
        StepValue::Real(r) => Some(*r),
        StepValue::Integer(i) => Some(*i as f64),
        _ => None,
    }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn as_int(v: &StepValue) -> Option<i64> {
    match v {
        StepValue::Integer(i) => Some(*i),
        StepValue::Real(r) => Some(*r as i64),
        _ => None,
    }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn as_ref_id(v: &StepValue) -> Option<u64> {
    if let StepValue::Reference(id) = v {
        Some(*id)
    } else {
        None
    }
}
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn as_agg(v: &StepValue) -> Option<&Vec<StepValue>> {
    if let StepValue::Aggregate(items) = v {
        Some(items)
    } else {
        None
    }
}
/// 🔁️ `(multiplicities, distinct_knots)` -> a flat knot vector, per ISO 10303-42's
/// `b_spline_curve_with_knots`/`b_spline_surface_with_knots` convention (each distinct knot value
/// repeated `multiplicity` times). Mirrored by `compress_knots` in the `📤️export` leaf.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn expand_knots(mults: &[StepValue], vals: &[StepValue]) -> Option<Vec<f64>> {
    if mults.len() != vals.len() {
        return None;
    }
    let mut out = Vec::new();
    for (m, v) in mults.iter().zip(vals.iter()) {
        let m = as_int(m)?;
        let v = as_real(v)?;
        if m < 0 {
            return None;
        }
        for _ in 0..m {
            out.push(v);
        }
    }
    Some(out)
}
//#endregion 🔖️ValueAccess

//#region 🔖️Resolver
/// 🔎️ Id-keyed entity lookup + typed geometry resolvers over one `StepSnapshot`'s entity graph.
struct Resolver<'a> {
    by_id: HashMap<u64, &'a StepEntity>,
}

impl<'a> Resolver<'a> {
    fn new(step: &'a StepSnapshot) -> Self {
        Self { by_id: step.entities.iter().map(|e| (e.id, e)).collect() }
    }
    fn get(&self, id: u64) -> Option<&'a StepEntity> {
        self.by_id.get(&id).copied()
    }
    fn point(&self, id: u64) -> Result<SemioPoint3, String> {
        let e = self.get(id).ok_or_else(|| format!("dangling CARTESIAN_POINT reference #{id}"))?;
        let args = args_for_type(e, "CARTESIAN_POINT").ok_or_else(|| format!("#{id} is not a CARTESIAN_POINT"))?;
        let coords = args.get(1).and_then(as_agg).ok_or_else(|| format!("CARTESIAN_POINT #{id}: coordinates not a list"))?;
        Ok(SemioPoint3 {
            x: coords.first().and_then(as_real).ok_or_else(|| format!("CARTESIAN_POINT #{id}: missing x"))?,
            y: coords.get(1).and_then(as_real).ok_or_else(|| format!("CARTESIAN_POINT #{id}: missing y"))?,
            z: coords.get(2).and_then(as_real).unwrap_or(0.0),
        })
    }
    fn direction(&self, id: u64) -> Result<SemioPoint3, String> {
        let e = self.get(id).ok_or_else(|| format!("dangling DIRECTION reference #{id}"))?;
        let args = args_for_type(e, "DIRECTION").ok_or_else(|| format!("#{id} is not a DIRECTION"))?;
        let coords = args.get(1).and_then(as_agg).ok_or_else(|| format!("DIRECTION #{id}: ratios not a list"))?;
        Ok(SemioPoint3 {
            x: coords.first().and_then(as_real).ok_or_else(|| format!("DIRECTION #{id}: missing x"))?,
            y: coords.get(1).and_then(as_real).ok_or_else(|| format!("DIRECTION #{id}: missing y"))?,
            z: coords.get(2).and_then(as_real).unwrap_or(0.0),
        })
    }
    fn vector_direction(&self, id: u64) -> Result<SemioPoint3, String> {
        let e = self.get(id).ok_or_else(|| format!("dangling VECTOR reference #{id}"))?;
        let args = args_for_type(e, "VECTOR").ok_or_else(|| format!("#{id} is not a VECTOR"))?;
        let dir_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("VECTOR #{id}: orientation not a reference"))?;
        let direction = self.direction(dir_ref)?;
        let magnitude = args.get(2).and_then(as_real).ok_or_else(|| format!("VECTOR #{id}: magnitude not a number"))?;
        let norm = direction.x.hypot(direction.y).hypot(direction.z);
        if !norm.is_finite() || norm == 0.0 || !magnitude.is_finite() || magnitude <= 0.0 {
            return Err(format!("VECTOR #{id}: invalid direction or magnitude"));
        }
        Ok(SemioPoint3 { x: direction.x / norm * magnitude, y: direction.y / norm * magnitude, z: direction.z / norm * magnitude })
    }
    fn axis_placement(&self, id: u64) -> Result<(SemioPoint3, SemioPoint3), String> {
        let e = self.get(id).ok_or_else(|| format!("dangling AXIS2_PLACEMENT_3D reference #{id}"))?;
        let args = args_for_type(e, "AXIS2_PLACEMENT_3D").ok_or_else(|| format!("#{id} is not an AXIS2_PLACEMENT_3D"))?;
        let loc_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("AXIS2_PLACEMENT_3D #{id}: location not a reference"))?;
        let origin = self.point(loc_ref)?;
        let axis = match args.get(2) {
            Some(StepValue::Reference(r)) => {
                let direction = self.direction(*r)?;
                let norm = direction.x.hypot(direction.y).hypot(direction.z);
                if !norm.is_finite() || norm == 0.0 { return Err(format!("AXIS2_PLACEMENT_3D #{id}: invalid axis")); }
                SemioPoint3 { x: direction.x / norm, y: direction.y / norm, z: direction.z / norm }
            }
            Some(StepValue::Unset) => SemioPoint3 { x: 0.0, y: 0.0, z: 1.0 },
            _ => return Err(format!("AXIS2_PLACEMENT_3D #{id}: invalid axis reference")),
        };
        Ok((origin, axis))
    }

    /// 🧵️ `LINE`/`CIRCLE`/`ELLIPSE`/`B_SPLINE_CURVE_WITH_KNOTS` (+ `RATIONAL_B_SPLINE_CURVE`) ->
    /// `BrepCurve`. `Err` for any other curve entity — see module doc comment.
    fn curve(&self, id: u64) -> Result<BrepCurve, String> {
        let e = self.get(id).ok_or_else(|| format!("dangling curve reference #{id}"))?;
        if let Some(args) = args_for_type(e, "LINE") {
            let point_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("LINE #{id}: pnt not a reference"))?;
            let vector_ref = args.get(2).and_then(as_ref_id).ok_or_else(|| format!("LINE #{id}: dir not a reference"))?;
            return Ok(BrepCurve::Line { origin: self.point(point_ref)?, direction: self.vector_direction(vector_ref)? });
        }
        if let Some(args) = args_for_type(e, "CIRCLE") {
            let pos_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("CIRCLE #{id}: position not a reference"))?;
            let (center, axis) = self.axis_placement(pos_ref)?;
            let radius = args.get(2).and_then(as_real).ok_or_else(|| format!("CIRCLE #{id}: radius not numeric"))?;
            return Ok(BrepCurve::Circle { center, axis, radius });
        }
        if let Some(args) = args_for_type(e, "ELLIPSE") {
            let pos_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("ELLIPSE #{id}: position not a reference"))?;
            let (center, axis) = self.axis_placement(pos_ref)?;
            let semi1 = args.get(2).and_then(as_real).ok_or_else(|| format!("ELLIPSE #{id}: semi_axis_1 not numeric"))?;
            let semi2 = args.get(3).and_then(as_real).ok_or_else(|| format!("ELLIPSE #{id}: semi_axis_2 not numeric"))?;
            return Ok(BrepCurve::Ellipse { center, axis, radius_major: semi1.max(semi2), radius_minor: semi1.min(semi2) });
        }
        if let Some(args) = args_for_type(e, "B_SPLINE_CURVE_WITH_KNOTS") {
            let degree = args.get(1).and_then(as_int).ok_or_else(|| format!("B_SPLINE_CURVE_WITH_KNOTS #{id}: degree not integer"))? as u32;
            let cp_refs = args.get(2).and_then(as_agg).ok_or_else(|| format!("B_SPLINE_CURVE_WITH_KNOTS #{id}: control_points_list not a list"))?;
            let mut control_points = Vec::with_capacity(cp_refs.len());
            for cp in cp_refs {
                let r = as_ref_id(cp).ok_or_else(|| format!("B_SPLINE_CURVE_WITH_KNOTS #{id}: control point not a reference"))?;
                control_points.push(self.point(r)?);
            }
            let mults = args.get(6).and_then(as_agg).ok_or_else(|| format!("B_SPLINE_CURVE_WITH_KNOTS #{id}: knot_multiplicities not a list"))?;
            let vals = args.get(7).and_then(as_agg).ok_or_else(|| format!("B_SPLINE_CURVE_WITH_KNOTS #{id}: knots not a list"))?;
            let knots = expand_knots(mults, vals).ok_or_else(|| format!("B_SPLINE_CURVE_WITH_KNOTS #{id}: malformed knot vector"))?;
            let weights = match args_for_type(e, "RATIONAL_B_SPLINE_CURVE") {
                Some(wargs) => {
                    let wagg = wargs.first().and_then(as_agg).ok_or_else(|| format!("RATIONAL_B_SPLINE_CURVE #{id}: weights_data not a list"))?;
                    wagg.iter().map(|w| as_real(w).ok_or_else(|| format!("RATIONAL_B_SPLINE_CURVE #{id}: weight not numeric"))).collect::<Result<Vec<_>, _>>()?
                }
                None => vec![1.0; control_points.len()],
            };
            return Ok(BrepCurve::Nurbs { control_points, weights, degree, knots });
        }
        Err(format!("edge references unsupported curve entity #{id} ({:?}) -- no BrepCurve variant covers it", e.name))
    }

    /// 🗺️ `PLANE`/`CYLINDRICAL_SURFACE`/`CONICAL_SURFACE`/`SPHERICAL_SURFACE`/
    /// `TOROIDAL_SURFACE`/`B_SPLINE_SURFACE_WITH_KNOTS` (+ `RATIONAL_B_SPLINE_SURFACE`) ->
    /// `BrepSurface`. `Err` for any other surface entity — see module doc comment.
    fn surface(&self, id: u64) -> Result<BrepSurface, String> {
        let e = self.get(id).ok_or_else(|| format!("dangling surface reference #{id}"))?;
        if let Some(args) = args_for_type(e, "PLANE") {
            let pos_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("PLANE #{id}: position not a reference"))?;
            let (origin, normal) = self.axis_placement(pos_ref)?;
            return Ok(BrepSurface::Plane { origin, normal });
        }
        if let Some(args) = args_for_type(e, "CYLINDRICAL_SURFACE") {
            let pos_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("CYLINDRICAL_SURFACE #{id}: position not a reference"))?;
            let (origin, axis) = self.axis_placement(pos_ref)?;
            let radius = args.get(2).and_then(as_real).ok_or_else(|| format!("CYLINDRICAL_SURFACE #{id}: radius not numeric"))?;
            return Ok(BrepSurface::Cylinder { origin, axis, radius });
        }
        if let Some(args) = args_for_type(e, "CONICAL_SURFACE") {
            let pos_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("CONICAL_SURFACE #{id}: position not a reference"))?;
            let (origin, axis) = self.axis_placement(pos_ref)?;
            let radius = args.get(2).and_then(as_real).ok_or_else(|| format!("CONICAL_SURFACE #{id}: radius not numeric"))?;
            let half_angle = args.get(3).and_then(as_real).ok_or_else(|| format!("CONICAL_SURFACE #{id}: semi_angle not numeric"))?;
            return Ok(BrepSurface::Cone { origin, axis, radius, half_angle });
        }
        if let Some(args) = args_for_type(e, "SPHERICAL_SURFACE") {
            let pos_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("SPHERICAL_SURFACE #{id}: position not a reference"))?;
            let (center, _axis) = self.axis_placement(pos_ref)?;
            let radius = args.get(2).and_then(as_real).ok_or_else(|| format!("SPHERICAL_SURFACE #{id}: radius not numeric"))?;
            return Ok(BrepSurface::Sphere { center, radius });
        }
        if let Some(args) = args_for_type(e, "TOROIDAL_SURFACE") {
            let pos_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| format!("TOROIDAL_SURFACE #{id}: position not a reference"))?;
            let (center, axis) = self.axis_placement(pos_ref)?;
            let major_radius = args.get(2).and_then(as_real).ok_or_else(|| format!("TOROIDAL_SURFACE #{id}: major_radius not numeric"))?;
            let minor_radius = args.get(3).and_then(as_real).ok_or_else(|| format!("TOROIDAL_SURFACE #{id}: minor_radius not numeric"))?;
            return Ok(BrepSurface::Torus { center, axis, major_radius, minor_radius });
        }
        if let Some(args) = args_for_type(e, "B_SPLINE_SURFACE_WITH_KNOTS") {
            let degree_u = args.get(1).and_then(as_int).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: u_degree not integer"))? as u32;
            let degree_v = args.get(2).and_then(as_int).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: v_degree not integer"))? as u32;
            let rows = args.get(3).and_then(as_agg).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: control_points_list not a list"))?;
            let mut control_points = Vec::new();
            let mut v_count = 0u32;
            for row in rows {
                let row_agg = as_agg(row).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: control point row not a list"))?;
                v_count = row_agg.len() as u32;
                for cell in row_agg {
                    let r = as_ref_id(cell).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: control point not a reference"))?;
                    control_points.push(self.point(r)?);
                }
            }
            let u_count = rows.len() as u32;
            let u_mults = args.get(8).and_then(as_agg).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: u_multiplicities not a list"))?;
            let v_mults = args.get(9).and_then(as_agg).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: v_multiplicities not a list"))?;
            let u_knot_vals = args.get(10).and_then(as_agg).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: u_knots not a list"))?;
            let v_knot_vals = args.get(11).and_then(as_agg).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: v_knots not a list"))?;
            let knots_u = expand_knots(u_mults, u_knot_vals).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: malformed u knot vector"))?;
            let knots_v = expand_knots(v_mults, v_knot_vals).ok_or_else(|| format!("B_SPLINE_SURFACE_WITH_KNOTS #{id}: malformed v knot vector"))?;
            let weights = match args_for_type(e, "RATIONAL_B_SPLINE_SURFACE") {
                Some(wargs) => {
                    let wrows = wargs.first().and_then(as_agg).ok_or_else(|| format!("RATIONAL_B_SPLINE_SURFACE #{id}: weights_data not a list"))?;
                    let mut flat = Vec::new();
                    for wrow in wrows {
                        let wrow_agg = as_agg(wrow).ok_or_else(|| format!("RATIONAL_B_SPLINE_SURFACE #{id}: weight row not a list"))?;
                        for w in wrow_agg {
                            flat.push(as_real(w).ok_or_else(|| format!("RATIONAL_B_SPLINE_SURFACE #{id}: weight not numeric"))?);
                        }
                    }
                    flat
                }
                None => vec![1.0; control_points.len()],
            };
            return Ok(BrepSurface::Nurbs { control_points, weights, u_count, v_count, degree_u, degree_v, knots_u, knots_v });
        }
        Err(format!("face references unsupported surface entity #{id} ({:?}) -- no BrepSurface variant covers it", e.name))
    }
}
//#endregion 🔖️Resolver

//#region 🔖️Deserializer
const STEP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.step", standard: StandardId("ap214"), subset: SubsetId::ANY };
const SEMIO_BREP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("brep") };

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn step_err(message: &str) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("semio brep <- step: {message}")))
}

/// 🧩️ `s.stdio.step/ap214/✳️any` -> `s.stdio.semio/v1/brep`. Real entity-graph walk (module doc
/// comment) — never a `Default::default()` stub.
pub struct SemioBrepFromStep;

impl ArtifactDeserializer for SemioBrepFromStep {
    type From = StepSnapshot;
    type Into = SemioBrepSnapshot;
    const FROM: Dialect = STEP_DIALECT;
    const INTO: Dialect = SEMIO_BREP_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn deserialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::deserialize(from).await?);
        out = dropped(out, "semio.step-brep.presentation", from.entities.iter().filter(|entity| matches!(entity.name.as_str(), "STYLED_ITEM" | "COLOUR_RGB")).count(), "STEP colors and styles were dropped.", "STEP-Farben und -Stile wurden verworfen.");
        out = dropped(out, "semio.step-brep.products", from.entities.iter().filter(|entity| entity.name == "PRODUCT").count(), "STEP product records were dropped.", "STEP-Produktdatensätze wurden verworfen.");
        let resolver = Resolver::new(from);
        let mut placements = std::collections::HashSet::new();
        for entity in &from.entities {
            let geometry = args_for_type(entity, "EDGE_CURVE").and_then(|args| args.get(3)).or_else(|| args_for_type(entity, "ADVANCED_FACE").and_then(|args| args.get(2))).and_then(as_ref_id).and_then(|id| resolver.get(id));
            if let Some(geometry) = geometry {
                for name in ["CIRCLE", "ELLIPSE", "PLANE", "CYLINDRICAL_SURFACE", "CONICAL_SURFACE", "SPHERICAL_SURFACE", "TOROIDAL_SURFACE"] {
                    if let Some(placement) = args_for_type(geometry, name).and_then(|args| args.get(1)).and_then(as_ref_id) { placements.insert(placement); }
                }
            }
        }
        let count = placements.into_iter().filter(|id| resolver.get(*id).and_then(|entity| args_for_type(entity, "AXIS2_PLACEMENT_3D")).and_then(|args| args.get(3)).and_then(as_ref_id).is_some()).count();
        out = dropped(out, "semio.step-brep.placement-reference-direction", count, "STEP placement reference directions were not retained.", "STEP-Platzierungsreferenzrichtungen wurden nicht erhalten.");
        Ok(out)
    }

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let resolver = Resolver::new(from);
        let mut vertices = Vec::new();
        let mut edges = Vec::new();
        let mut loops = Vec::new();
        let mut faces = Vec::new();
        let mut reversed_bounds = HashMap::new();
        let mut shells = Vec::new();
        let mut solids = Vec::new();

        for e in &from.entities {
            if has_type(e, "VERTEX_POINT") {
                let args = args_for_type(e, "VERTEX_POINT").expect("has_type just confirmed VERTEX_POINT");
                let point_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| step_err(&format!("VERTEX_POINT #{}: vertex_geometry not a reference", e.id)))?;
                let point = resolver.point(point_ref).map_err(|error| step_err(&error))?;
                vertices.push(BrepVertex { id: format!("v{}", e.id), point, tol: 0.0 });
            }
            if has_type(e, "EDGE_CURVE") {
                let args = args_for_type(e, "EDGE_CURVE").expect("has_type just confirmed EDGE_CURVE");
                match args.get(4) {
                    Some(StepValue::Enum(value)) if value.eq_ignore_ascii_case("T") => {}
                    Some(StepValue::Enum(value)) if value.eq_ignore_ascii_case("F") => return Err(step_err(&format!("EDGE_CURVE #{}: reversed curve sense is not represented", e.id))),
                    _ => return Err(step_err(&format!("EDGE_CURVE #{}: invalid curve sense", e.id))),
                }
                let start_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| step_err(&format!("EDGE_CURVE #{}: edge_start not a reference", e.id)))?;
                let end_ref = args.get(2).and_then(as_ref_id).ok_or_else(|| step_err(&format!("EDGE_CURVE #{}: edge_end not a reference", e.id)))?;
                let curve_ref = args.get(3).and_then(as_ref_id).ok_or_else(|| step_err(&format!("EDGE_CURVE #{}: edge_geometry not a reference", e.id)))?;
                let curve = resolver.curve(curve_ref).map_err(|error| step_err(&error))?;
                edges.push(BrepEdge { id: format!("e{}", e.id), start_vertex: format!("v{start_ref}"), end_vertex: format!("v{end_ref}"), curve, tol: 0.0 });
            }
            if has_type(e, "EDGE_LOOP") {
                let args = args_for_type(e, "EDGE_LOOP").expect("has_type just confirmed EDGE_LOOP");
                let edge_refs = args.get(1).and_then(as_agg).ok_or_else(|| step_err(&format!("EDGE_LOOP #{}: edge_list not a list", e.id)))?;
                let mut members = Vec::with_capacity(edge_refs.len());
                for oe in edge_refs {
                    let oe_id = as_ref_id(oe).ok_or_else(|| step_err(&format!("EDGE_LOOP #{}: edge_list entry not a reference", e.id)))?;
                    let oe_entity = resolver.get(oe_id).ok_or_else(|| step_err(&format!("EDGE_LOOP #{}: dangling ORIENTED_EDGE #{oe_id}", e.id)))?;
                    let oe_args = args_for_type(oe_entity, "ORIENTED_EDGE").ok_or_else(|| step_err(&format!("EDGE_LOOP #{}: #{oe_id} is not an ORIENTED_EDGE", e.id)))?;
                    let edge_ref = oe_args.get(3).and_then(as_ref_id).ok_or_else(|| step_err(&format!("ORIENTED_EDGE #{oe_id}: edge_element not a reference")))?;
                    let orientation = matches!(oe_args.get(4), Some(StepValue::Enum(s)) if s == "T");
                    members.push(BrepLoopEdge { edge: format!("e{edge_ref}"), orientation });
                }
                loops.push(BrepLoop { id: format!("l{}", e.id), edges: members });
            }
            if has_type(e, "ADVANCED_FACE") {
                let args = args_for_type(e, "ADVANCED_FACE").expect("has_type just confirmed ADVANCED_FACE");
                let bound_refs = args.get(1).and_then(as_agg).ok_or_else(|| step_err(&format!("ADVANCED_FACE #{}: bounds not a list", e.id)))?;
                let mut outer_loop: Option<String> = None;
                let mut inner_loops = Vec::new();
                for bound in bound_refs {
                    let bound_id = as_ref_id(bound).ok_or_else(|| step_err(&format!("ADVANCED_FACE #{}: bound entry not a reference", e.id)))?;
                    let bound_entity = resolver.get(bound_id).ok_or_else(|| step_err(&format!("ADVANCED_FACE #{}: dangling bound #{bound_id}", e.id)))?;
                    let is_outer = has_type(bound_entity, "FACE_OUTER_BOUND");
                    let bound_args =
                        args_for_type(bound_entity, "FACE_OUTER_BOUND").or_else(|| args_for_type(bound_entity, "FACE_BOUND")).ok_or_else(|| step_err(&format!("ADVANCED_FACE #{}: #{bound_id} is neither FACE_BOUND nor FACE_OUTER_BOUND", e.id)))?;
                    let loop_ref = bound_args.get(1).and_then(as_ref_id).ok_or_else(|| step_err(&format!("bound #{bound_id}: bound not a reference")))?;
                    let loop_id = match bound_args.get(2) {
                        Some(StepValue::Enum(value)) if value.eq_ignore_ascii_case("T") => format!("l{loop_ref}"),
                        Some(StepValue::Enum(value)) if value.eq_ignore_ascii_case("F") => {
                            reversed_bounds.insert(bound_id, loop_ref);
                            format!("lb{bound_id}")
                        }
                        _ => return Err(step_err(&format!("bound #{bound_id}: invalid orientation"))),
                    };
                    if is_outer || outer_loop.is_none() {
                        if outer_loop.is_some() {
                            inner_loops.push(loop_id);
                        } else {
                            outer_loop = Some(loop_id);
                        }
                    } else {
                        inner_loops.push(loop_id);
                    }
                }
                let outer_loop = outer_loop.ok_or_else(|| step_err(&format!("ADVANCED_FACE #{}: no bound resolved to an outer loop", e.id)))?;
                let surface_ref = args.get(2).and_then(as_ref_id).ok_or_else(|| step_err(&format!("ADVANCED_FACE #{}: face_geometry not a reference", e.id)))?;
                let surface = resolver.surface(surface_ref).map_err(|error| step_err(&error))?;
                let orientation = matches!(args.get(3), Some(StepValue::Enum(s)) if s == "T");
                faces.push(BrepFace { id: format!("f{}", e.id), outer_loop, inner_loops, surface, orientation, tol: 0.0 });
            }
            if has_type(e, "CLOSED_SHELL") || has_type(e, "OPEN_SHELL") {
                let args = args_for_type(e, "CLOSED_SHELL").or_else(|| args_for_type(e, "OPEN_SHELL")).expect("has_type just confirmed a shell type");
                let face_refs = args.get(1).and_then(as_agg).ok_or_else(|| step_err(&format!("shell #{}: cfs_faces not a list", e.id)))?;
                let mut members = Vec::with_capacity(face_refs.len());
                for f in face_refs {
                    let f_ref = as_ref_id(f).ok_or_else(|| step_err(&format!("shell #{}: face entry not a reference", e.id)))?;
                    members.push(BrepShellFace { face: format!("f{f_ref}"), orientation: true });
                }
                shells.push(BrepShell { id: format!("s{}", e.id), faces: members });
            }
            if has_type(e, "MANIFOLD_SOLID_BREP") {
                let args = args_for_type(e, "MANIFOLD_SOLID_BREP").expect("has_type just confirmed MANIFOLD_SOLID_BREP");
                let outer_ref = args.get(1).and_then(as_ref_id).ok_or_else(|| step_err(&format!("MANIFOLD_SOLID_BREP #{}: outer not a reference", e.id)))?;
                let mut members = vec![BrepSolidShell { shell: format!("s{outer_ref}"), is_void: false }];
                if let Some(vargs) = args_for_type(e, "BREP_WITH_VOIDS") {
                    let void_refs = vargs.first().and_then(as_agg).ok_or_else(|| step_err(&format!("BREP_WITH_VOIDS on #{}: voids not a list", e.id)))?;
                    for v in void_refs {
                        let v_ref = as_ref_id(v).ok_or_else(|| step_err(&format!("BREP_WITH_VOIDS on #{}: void entry not a reference", e.id)))?;
                        members.push(BrepSolidShell { shell: format!("s{v_ref}"), is_void: true });
                    }
                }
                solids.push(BrepSolid { id: format!("so{}", e.id), shells: members });
            }
        }

        let mut reversed_bounds: Vec<_> = reversed_bounds.into_iter().collect();
        reversed_bounds.sort_unstable_by_key(|(bound, _)| *bound);
        for (bound, source) in reversed_bounds {
            let original = loops.iter().find(|item| item.id == format!("l{source}")).ok_or_else(|| step_err(&format!("bound #{bound}: missing EDGE_LOOP #{source}")))?;
            let members = original.edges.iter().rev().map(|edge| BrepLoopEdge { edge: edge.edge.clone(), orientation: !edge.orientation }).collect();
            loops.push(BrepLoop { id: format!("lb{bound}"), edges: members });
        }

        Ok(SemioBrepSnapshot { schema: STDIO_SEMIOBREP_DOCUMENT_SCHEMA.into(), vertices, edges, loops, faces, shells, solids, coedges: Vec::new(), next_label: 0 })
    }
}
//#endregion 🔖️Deserializer

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
