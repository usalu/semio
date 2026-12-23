//! 📊️ model -> `s.stdio.semio@v1/table`: one row per zone.

use super::{loss, physics_losses, plain_model};
use crate::snapshot::{energy_zones_table_from_model, EnergyModelSnapshot};
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::ValueError;
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;

/// 📊️ The zone schedule table of an energy model.
pub fn table_of(snapshot: &EnergyModelSnapshot) -> Result<(SemioTableSnapshot, Vec<Diagnostic>), ValueError> {
    let mut diagnostics = physics_losses(&plain_model(snapshot)?);
    diagnostics.push(loss("energy.hub.geometry-dropped", "only zone rows are carried; surfaces, windows and spaces are not"));
    Ok((energy_zones_table_from_model(&snapshot.model.read()), diagnostics))
}
