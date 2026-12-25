//! 👁️ The live preview one tick carries as camelCase JSON, built from a session alone. Amendments keep it valid,
//! so it is not tied to the base revision.

use super::session::Nest3dNestSession;
use crate::problem::Nest3dViolation;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{Placement3d, PlacementKey};

/// 🫙️ Figures of one used container copy.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Nest3dCargoView {
    pub container_id: String,
    pub container_copy: u32,
    pub mass: f64,
    pub centre_of_mass: Vec<f64>,
    pub height: f64,
    pub fill: f64,
}

/// 👁️ The layout being worked on, the best one so far and its figures.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Nest3dRunView {
    pub phase: String,
    pub live: Vec<Placement3d>,
    pub best: Vec<Placement3d>,
    pub placed: u32,
    pub unplaced: u32,
    pub utilisation: f64,
    pub used_containers: u32,
    pub height: f64,
    pub iterations: u64,
    pub work_units: u64,
    pub history: Vec<f64>,
    pub unplaced_keys: Vec<PlacementKey>,
    pub overlapping: Vec<PlacementKey>,
    pub containers: Vec<Nest3dCargoView>,
    pub sequence: Vec<PlacementKey>,
    pub conflicts: Vec<Nest3dViolation>,
    pub refusal: Option<String>,
}

/// 🧮️ The figures that only change with the best layout, kept between ticks.
#[derive(Default)]
pub struct Nest3dViewCache {
    best: Option<Vec<Placement3d>>,
    containers: Vec<Nest3dCargoView>,
    sequence: Vec<PlacementKey>,
    conflicts: Vec<Nest3dViolation>,
}

impl Nest3dViewCache {
    /// 🔄️ Forgets the figures, after the document changed.
    pub fn clear(&mut self) {
        self.best = None;
    }

    fn refresh(&mut self, session: &Nest3dNestSession, best: &[Placement3d]) {
        if self.best.as_deref() == Some(best) {
            return;
        }
        self.best = Some(best.to_vec());
        self.conflicts = session.conflicts();
        let report = session.report();
        let base = session.base();
        let mut containers: Vec<&str> = base.containers.iter().map(|container| container.id.as_str()).collect();
        containers.sort_unstable();
        self.containers = report
            .iter()
            .flat_map(|report| &report.containers)
            .filter_map(|cargo| Some(Nest3dCargoView { container_id: containers.get(cargo.stock.stock as usize)?.to_string(), container_copy: cargo.stock.copy, mass: cargo.mass, centre_of_mass: cargo.centre_of_mass.to_vec(), height: cargo.height, fill: cargo.fill }))
            .collect();
        self.sequence = report.iter().flat_map(|report| &report.sequence).filter_map(|instance| session.key(*instance)).collect();
    }

    /// 👁️ What the next preview shows.
    pub fn view(&mut self, session: &Nest3dNestSession) -> Nest3dRunView {
        let metrics = session.metrics();
        let best = session.best_rows();
        self.refresh(session, &best);
        Nest3dRunView {
            phase: metrics.phase.id().into(),
            live: session.live_rows(),
            best,
            placed: metrics.placed,
            unplaced: metrics.unplaced,
            utilisation: metrics.utilization,
            used_containers: metrics.used_stock,
            height: metrics.used_length,
            iterations: metrics.iterations,
            work_units: metrics.work_units,
            history: metrics.history.iter().map(|improvement| improvement.utilization).collect(),
            unplaced_keys: session.unplaced(),
            overlapping: session.overlapping(),
            containers: self.containers.clone(),
            sequence: self.sequence.clone(),
            conflicts: self.conflicts.clone(),
            refusal: session.refusal().map(Into::into),
        }
    }
}
