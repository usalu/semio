//! 👁️ The live preview one tick carries as camelCase JSON, built from a session alone. Amendments keep it valid,
//! so it is not tied to the base revision.

use super::session::Nest3dNestSession;
use crate::problem::Nest3dViolation;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_nest_3d_mut_any::schema::snapshot::{ContainerShape3d, Nest3dSnapshot, Objective3d, Placement3d, PlacementKey, Shape3d};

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

/// 📏️ The intersection volume, or the enclosure available from the preview budget.
#[derive(Clone, Copy, Debug, PartialEq, ToValue, FromValue)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum Nest3dVolumeMeasurement {
    Exact { volume: f64 },
    Bounds { lower: f64, upper: f64 },
    Unavailable,
}

/// 🧊️ One held box's measured intersection with its assigned container.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Nest3dHeldBoxVolume {
    pub instance: PlacementKey,
    pub measurement: Nest3dVolumeMeasurement,
    pub total: f64,
}

fn held_box_volume(base: &Nest3dSnapshot, row: &Placement3d) -> Option<Nest3dHeldBoxVolume> {
    let part = base.part(&row.part_id)?;
    let target = base.container(&row.container_id)?;
    let Shape3d::Box { width, depth, height } = &part.shape else { return None };
    let size = [*width, *depth, *height];
    let total = size.iter().product::<f64>();
    if !total.is_finite() || total <= 0.0 { return None; }
    let pose = row.pose;
    let translation = [pose.x, pose.y, pose.z];
    let rotation = [pose.qx, pose.qy, pose.qz, pose.qw];
    let measurement = match &target.shape {
        ContainerShape3d::Box { width, depth, height } => semio_s_plugin_nest_spatial::box_inside_box_volume(size, translation, rotation, [*width, *depth, *height])
            .map(|volume| Nest3dVolumeMeasurement::Exact { volume }),
        ContainerShape3d::Cylinder { radius, height } => semio_s_plugin_nest_spatial::box_inside_cylinder_volume(size, translation, rotation, *radius, *height)
            .map(|volume| Nest3dVolumeMeasurement::Exact { volume })
            .or_else(|| semio_s_plugin_nest_spatial::box_inside_cylinder_bounds(size, translation, rotation, *radius, *height, 256)
                .map(|bounds| Nest3dVolumeMeasurement::Bounds { lower: bounds.lower, upper: bounds.upper })),
        ContainerShape3d::Mesh { .. } | ContainerShape3d::MeshChild { .. } => None,
    }.unwrap_or(Nest3dVolumeMeasurement::Unavailable);
    Some(Nest3dHeldBoxVolume { instance: row.placement_key(), measurement, total })
}

/// 🤏️ The world-space origin of a held copy beyond the targets.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct Nest3dWaitingDrag {
    pub key: PlacementKey,
    pub position: [f64; 3],
}

/// 👁️ The layout being worked on, the best one so far and its figures.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Nest3dRunView {
    #[value(skip_serializing_if = "Option::is_none")]
    pub source_revision: Option<[u8; 32]>,
    pub phase: String,
    pub live: Vec<Placement3d>,
    #[value(skip_serializing_if = "Vec::is_empty")]
    pub retained_live: Vec<Placement3d>,
    #[value(skip_serializing_if = "Vec::is_empty")]
    pub waiting_drag: Vec<Nest3dWaitingDrag>,
    #[value(skip_serializing_if = "Vec::is_empty")]
    pub held_reservations_in_targets: Vec<PlacementKey>,
    pub best: Vec<Placement3d>,
    pub placed: u32,
    pub unplaced: u32,
    pub utilisation: f64,
    pub used_containers: u32,
    pub height: f64,
    pub packed_volume: f64,
    pub target_volume: Option<f64>,
    pub held_box_volumes: Vec<Nest3dHeldBoxVolume>,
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

impl Nest3dRunView {
    /// 🧤️ Retains the visible layout and current gestures while the next solver prepares.
    pub(super) fn preparing(session: &Nest3dNestSession, head: &Nest3dSnapshot) -> Self {
        use std::collections::BTreeMap;
        let mut retained = Self { phase: "preparing".into(), retained_live: session.live_rows(), ..Default::default() };
        let holds: BTreeMap<_, _> = session.preparing_held_rows().map(|row| (row.placement_key(), row)).collect();
        retained.retained_live.retain(|row| !holds.contains_key(&row.placement_key()));
        for (key, row) in holds {
            if row.container_id.is_empty() {
                retained.waiting_drag.push(Nest3dWaitingDrag { key, position: [row.pose.x, row.pose.y, row.pose.z] });
            } else {
                if head.is_waiting_reserved(&key) { retained.held_reservations_in_targets.push(key); }
                retained.retained_live.push(row.clone());
            }
        }
        retained.retain_current_stock(head);
        retained
    }

    /// 📦️ The placement rows drawn by the layout window.
    pub fn displayed_rows(&self) -> &[Placement3d] {
        if self.phase == "preparing" && self.live.is_empty() && self.best.is_empty() { &self.retained_live } else { &self.live }
    }

    /// 🧭️ A preparing run without geometry leaves the authored placements in view.
    pub fn placement_preview(&self) -> Option<&[Placement3d]> {
        (self.phase != "preparing" || !self.live.is_empty() || !self.best.is_empty()).then_some(&self.live)
    }

    /// 🖥️ The placement paint and hit targets during replacement preparation.
    pub fn display_preview(&self) -> Option<&[Placement3d]> {
        self.placement_preview().or_else(|| (!self.displayed_rows().is_empty() || !self.waiting_drag.is_empty()).then(|| self.displayed_rows()))
    }

    /// 🧺️ Projects the preview through the present copy and reservation inventory.
    pub fn retain_current_stock(&mut self, document: &Nest3dSnapshot) {
        use std::collections::BTreeMap;
        let parts: BTreeMap<_, _> = document.parts.iter().map(|part| (part.id.as_str(), part.quantity)).collect();
        let targets: BTreeMap<_, _> = document.containers.iter().map(|target| (target.id.as_str(), target.quantity)).collect();
        let admitted = |row: &Placement3d| {
            parts.get(row.part_id.as_str()).is_some_and(|count| row.copy < *count)
                && targets.get(row.container_id.as_str()).is_some_and(|count| row.container_copy < *count)
        };
        let before = self.live.len();
        let listed = |keys: &[PlacementKey], row: &Placement3d| {
            let copy = (row.part_id.as_str(), row.copy);
            keys.binary_search_by(|key| (key.part_id.as_str(), key.copy).cmp(&copy)).is_ok()
        };
        let reserved = |row: &Placement3d| listed(&document.waiting_reservations, row);
        let visible = |row: &Placement3d| admitted(row) && (!reserved(row) || listed(&self.held_reservations_in_targets, row));
        self.live.retain(visible);
        if before != self.live.len() && !self.held_box_volumes.is_empty() {
            let projected: std::collections::BTreeSet<_> = self.live.iter().map(|row| (row.part_id.as_str(), row.copy)).collect();
            self.held_box_volumes.retain(|volume| projected.contains(&(volume.instance.part_id.as_str(), volume.instance.copy)));
        }
        self.best.retain(|row| admitted(row) && !reserved(row));
        self.waiting_drag.retain(|drag| parts.get(drag.key.part_id.as_str()).is_some_and(|count| drag.key.copy < *count));
        if self.phase == "preparing" && (!self.retained_live.is_empty() || !self.waiting_drag.is_empty()) {
            let mut retained = BTreeMap::new();
            let previous = std::mem::take(&mut self.retained_live).into_iter().filter(visible);
            let authored = document.placements.iter().filter(|row| visible(row)).cloned();
            for row in previous.chain(authored) { retained.insert(row.placement_key(), row); }
            self.retained_live = retained.into_values().collect();
        }
    }
}

/// 🧮️ The figures that only change with the best layout, kept between ticks.
#[derive(Default)]
pub struct Nest3dViewCache {
    best: Option<Vec<Placement3d>>,
    held_box_volumes: Option<Vec<Nest3dHeldBoxVolume>>,
    packed_volume: f64,
    containers: Vec<Nest3dCargoView>,
    sequence: Vec<PlacementKey>,
    conflicts: Vec<Nest3dViolation>,
}

impl Nest3dViewCache {
    /// 🔄️ Forgets the figures, after the document changed.
    pub fn clear(&mut self) {
        self.best = None;
        self.held_box_volumes = None;
    }

    fn refresh(&mut self, session: &Nest3dNestSession, best: &[Placement3d]) {
        if self.best.as_deref() == Some(best) {
            return;
        }
        self.best = Some(best.to_vec());
        self.conflicts = session.conflicts();
        let report = session.report();
        self.packed_volume = report.as_ref().map_or(0.0, |report| report.packed_volume);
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
        let base = session.base();
        let subset = base.rules.objective == Objective3d::SubsetSum;
        let held_box_volumes = self.held_box_volumes.get_or_insert_with(|| {
            if subset { session.held_rows().filter_map(|row| held_box_volume(base, row)).collect() } else { Vec::new() }
        });
        Nest3dRunView {
            source_revision: None,
            phase: metrics.phase.id().into(),
            live: session.live_rows(),
            retained_live: Vec::new(),
            waiting_drag: session.held_rows().filter(|row| row.container_id.is_empty()).map(|row| Nest3dWaitingDrag {
                key: row.placement_key(), position: [row.pose.x, row.pose.y, row.pose.z],
            }).collect(),
            held_reservations_in_targets: session.held_rows().filter_map(|row| {
                let key = row.placement_key();
                (!row.container_id.is_empty() && base.is_waiting_reserved(&key)).then_some(key)
            }).collect(),
            best,
            placed: metrics.placed,
            unplaced: metrics.unplaced,
            utilisation: metrics.utilization,
            used_containers: metrics.used_stock,
            height: metrics.used_length,
            packed_volume: self.packed_volume,
            target_volume: base.rules.target_volume.filter(|_| subset),
            held_box_volumes: held_box_volumes.clone(),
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
