//! 🧊️ Authored solid footprint draft, before an extrusion publishes to the document.

use semio_framework_dsl_record_derive::DslRecord;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemAxis;
use semio_s_fem_mesh::{HoleBoundary, polygon_topology};

#[path = "🔺️footprint/🦀️.rs"]
mod footprint;
use footprint::{Refusal, Ring, append_point, close_ring};
#[path = "🫧️transient/🦀️.rs"]
pub(crate) mod transient;
#[path = "🎮️commands/🦀️.rs"]
pub(super) mod commands;
#[path = "🖼️render/🦀️.rs"]
pub(super) mod render;

pub(super) const UTILITY: &str = "drawSolid";
pub(super) const DIALOG: &str = "drawSolidProperties";

#[derive(Clone, Debug, Default, PartialEq, DslRecord, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FootprintDraft {
    #[dsl(block)]
    closed: Vec<Ring>,
    #[dsl(block)]
    open: Ring,
}

impl FootprintDraft {
    /// 📍️ Accepts only the position projected onto the addressed drafting plane.
    pub(super) fn click(&mut self, axis: FemAxis, coordinate: f64, world: [f64; 3]) -> Result<bool, semio_plugin::Fault> {
        let (point, altitude) = axis.from_world(world);
        if !coordinate.is_finite() || altitude != coordinate {
            return Err(semio_plugin::Fault::from("fem3d.draw-solid.plane"));
        }
        append_point(&self.closed, &mut self.open, point).map_err(fault)
    }

    /// 🔒️ Closes the active outline or opening, leaving an invalid draft available for correction.
    pub(super) fn finish_ring(&mut self) -> Result<(), semio_plugin::Fault> {
        close_ring(&mut self.closed, &mut self.open, valid_footprint).map_err(fault)
    }

    /// 🧱️ Gets checked arguments for the normal Add Solid form.
    pub(super) fn finish(mut self, axis: FemAxis, coordinate: f64) -> Result<semio_framework_value::DslValue, semio_plugin::Fault> {
        use semio_framework_value::ToValue;
        if self.closed.is_empty() || !self.open.is_empty() {
            self.finish_ring()?;
        }
        Ok(semio_framework_value::DslValue::Object(vec![
            ("outline".into(), self.closed[0].to_value()),
            ("holes".into(), self.closed[1..].to_vec().to_value()),
            ("axis".into(), axis.key().to_value()),
            ("baseZ".into(), coordinate.to_value()),
        ]))
    }

    /// 🖼️ Borrows preview rings without merging their boundaries.
    pub(super) fn rings(&self) -> impl Iterator<Item = (&[[f64; 2]], bool)> {
        self.closed.iter().map(|ring| (ring.as_slice(), true))
            .chain(std::iter::once((self.open.as_slice(), false)).filter(|(ring, _)| !ring.is_empty()))
    }
}

fn valid_footprint(closed: &[Ring], open: &[[f64; 2]]) -> bool {
    match closed.split_first() {
        None => polygon_topology(open, &[], HoleBoundary::InteriorOnly).is_ok(),
        Some((outline, holes)) => {
            let mut candidate = holes.to_vec();
            candidate.push(open.to_vec());
            polygon_topology(outline, &candidate, HoleBoundary::InteriorOnly).is_ok()
        }
    }
}

fn fault(refusal: Refusal) -> semio_plugin::Fault {
    semio_plugin::Fault::from(match refusal {
        Refusal::NonFinitePoint => "fem3d.draw-solid.point",
        Refusal::RepeatedPoint => "fem3d.draw-solid.repeated-point",
        Refusal::PointLimit => "fem3d.draw-solid.capacity",
        Refusal::IncompleteRing => "fem3d.draw-solid.incomplete-ring",
        Refusal::InvalidFootprint => "fem3d.draw-solid.invalid-footprint",
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
