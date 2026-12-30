//! 🧮️ Paid custody for the resumable native specular cursor.

use semio_acoustic_simulation::{specular::SpecularCursor, Directivity};
use super::super::room_codec::AcousticSnapshot;
use semio_framework_job::{OriginalConstructionAdmission, OriginalConstructionDemand, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 🌱️ Fixed pair coordinates and identifiers retained independently of the document snapshot.
pub(super) struct SpecularSeed {
    room: semio_acoustic_simulation::Room,
    source_id: [u8;512], source_len: usize,
    source_position: semio_acoustic_simulation::Position, source_power: f64,
    source_heading: f64, source_directivity: Directivity,
    receiver_id: [u8;512], receiver_len: usize,
    receiver_position: semio_acoustic_simulation::Position,
    pub(super) max_order: u32,
}
impl SpecularSeed {
    pub(super) fn from_snapshot(snapshot: &AcousticSnapshot, selection: &super::specular_config::SpecularSelection) -> Result<Self, ValueError> {
        if !selection.valid() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "invalid specular selection")); }
        let pair = super::super::wire::project_specular_selected_pair(&snapshot.scene, &selection.source_id, &selection.receiver_id)
            .map_err(|_| ValueError::literal(ValueRefusalKind::InvalidValue, "specular room pair is invalid"))?;
        semio_acoustic_simulation::specular::validate_pair(&pair.room, pair.source_position, pair.receiver_position)
            .map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))?;
        if pair.source_id.len() > 512 || pair.receiver_id.len() > 512 {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "specular pair identifier is too long"));
        }
        let mut source_id = [0;512];
        source_id[..pair.source_id.len()].copy_from_slice(pair.source_id.as_bytes());
        let mut receiver_id = [0;512];
        receiver_id[..pair.receiver_id.len()].copy_from_slice(pair.receiver_id.as_bytes());
        Ok(Self { room:pair.room, source_id, source_len:pair.source_id.len(), source_position:pair.source_position,
            source_power:pair.source_power, source_heading:pair.source_heading, source_directivity:pair.source_directivity, receiver_id, receiver_len:pair.receiver_id.len(), receiver_position:pair.receiver_position, max_order:selection.max_order })
    }
    fn source_id(&self) -> &str { std::str::from_utf8(&self.source_id[..self.source_len]).expect("seed contains UTF-8") }
    fn receiver_id(&self) -> &str { std::str::from_utf8(&self.receiver_id[..self.receiver_len]).expect("seed contains UTF-8") }
}

/// 🧮️ Owns a cursor and any unsettled construction receipt until paid retirement.
pub(super) struct SpecularCustody {
    admission: OriginalConstructionAdmission,
    cursor: Option<Box<SpecularCursor>>,
}

impl SpecularCustody {
    /// 🌱️ Creates empty custody without allocating a work cursor.
    pub(super) fn empty() -> Self {
        Self { admission: OriginalConstructionAdmission::default(), cursor: None }
    }

    /// 🏭️ Admits a cursor for a separately validated scene under the current original source.
    pub(super) fn admit(
        &mut self, seed: &SpecularSeed, order: u32, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let bytes = size_of::<SpecularCursor>();
        let copied = bytes + size_of::<Option<Box<SpecularCursor>>>();
        let demand = birth_demand();
        semio_framework_job::admit_original_construction_settled(
            cx, &mut self.admission, &mut self.cursor, demand, 2048,
            |_, reported| {
                let result = SpecularCursor::from_pair(&seed.room, seed.source_id(), seed.source_position, seed.source_power, seed.source_heading, seed.source_directivity, seed.receiver_id(), seed.receiver_position, order)
                    .map_err(|message| ValueError::literal(ValueRefusalKind::InvalidValue, message))
                    .map(|cursor| {
                        *reported = Some(bytes);
                        (Box::new(cursor), RetainedCloneProgress {
                            copied_items: 1, copied_bytes: copied, retained_capacity_bytes: bytes, ..Default::default()
                        })
                    });
                RetainedWorkOutcome { result, work: 2048 }
            },
        )
    }

    /// 🪞️ Borrows only a fully settled cursor.
    pub(super) fn cursor_mut(&mut self) -> Option<&mut SpecularCursor> {
        if self.admission.terminal_is_empty() { self.cursor.as_deref_mut() } else { None }
    }

    /// 📏️ Quotes the next cursor-release turn once construction has settled.
    pub(super) fn close_demand(&self) -> RetirementDemand {
        if !self.admission.terminal_is_empty() { self.admission.interrupted_retirement_demand() }
        else if self.cursor.is_some() {
            RetirementDemand { copy_bytes: size_of::<Option<Box<SpecularCursor>>>(), release_bytes: size_of::<SpecularCursor>(), depth: 1, ..Default::default() }
        } else { RetirementDemand::default() }
    }

    /// ♻️ Settles an interrupted receipt before releasing its retained candidate.
    pub(super) fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.admission.terminal_is_empty() {
            self.admission.retire_interrupted_step(cx)?;
            return Ok(false);
        }
        if self.cursor.is_none() { return Ok(true); }
        let demand = self.close_demand();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
        cx.consume_retained(progress)?;
        cx.consume_fuel(1);
        drop(self.cursor.take());
        Ok(true)
    }

    /// ✅️ Reports whether all cursor and receipt custody is retired.
    pub(super) fn terminal_is_empty(&self) -> bool {
        self.cursor.is_none() && self.admission.terminal_is_empty()
    }
}

fn birth_demand() -> OriginalConstructionDemand {
    let bytes = size_of::<SpecularCursor>();
    OriginalConstructionDemand { items: 1, copy_bytes: bytes + size_of::<Option<Box<SpecularCursor>>>(), capacity_bytes: bytes, release_bytes: 0, depth: 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pair_seed_is_inline_and_independent_of_snapshot_lifetime() {
        let snapshot = AcousticSnapshot::default();
        let seed = SpecularSeed::from_snapshot(&snapshot, &super::super::specular_config::SpecularSelection::default()).unwrap();
        drop(snapshot);
        assert_eq!(seed.source_id(), "source-1");
        assert_eq!(seed.receiver_id(), "receiver-1");
        assert!(!std::mem::needs_drop::<SpecularSeed>());
        assert!(std::mem::size_of::<SpecularSeed>() < 2048);
        assert!(SpecularCursor::from_pair(&seed.room, seed.source_id(), seed.source_position, seed.source_power, seed.source_heading, seed.source_directivity, seed.receiver_id(), seed.receiver_position, 2).is_ok());
    }
    #[test]
    fn seed_rejects_wall_mounted_pair_before_job_construction() {
        let mut scene = semio_acoustic_simulation::default_scene();
        scene.sources[0].position.x = 0.0;
        let snapshot = AcousticSnapshot { revision: 0, scene: super::super::super::wire::encode_scene(scene) };
        assert!(SpecularSeed::from_snapshot(&snapshot, &super::super::specular_config::SpecularSelection::default()).is_err());
    }
    #[test]
    fn chosen_ids_and_order_are_bound_to_the_seed() {
        let mut scene = semio_acoustic_simulation::default_scene();
        let mut source = scene.sources[0].clone();
        source.id = "source-2".into();
        source.position.x += 0.4;
        scene.sources.push(source);
        let mut receiver = scene.receivers[0].clone();
        receiver.id = "receiver-2".into();
        receiver.position.y += 0.4;
        scene.receivers.push(receiver);
        let snapshot = AcousticSnapshot { revision: 0, scene: super::super::super::wire::encode_scene(scene) };
        let fixture: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/native-specular-preferences.fixture.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let selection: super::super::specular_config::SpecularSelection = semio_framework_value::FromValue::from_value(fixture.get("selected").unwrap().clone()).unwrap();
        let seed = SpecularSeed::from_snapshot(&snapshot, &selection).unwrap();
        assert_eq!(seed.source_id(), "source-2");
        assert_eq!(seed.receiver_id(), "receiver-2");
        assert_eq!(seed.max_order, 12);
        let missing = super::super::specular_config::SpecularSelection { source_id:"missing".into(), ..selection };
        assert!(SpecularSeed::from_snapshot(&snapshot, &missing).is_err());
    }
    #[test]
    fn cursor_birth_quote_fits_four_kibibytes_including_settlement() {
        let (quote, _) = semio_framework_job::original_construction_settled_quote::<Box<SpecularCursor>>(birth_demand(), 2048).unwrap();
        assert!(quote.copy_bytes <= 4096, "settled copy quote: {}", quote.copy_bytes);
        assert!(quote.capacity_bytes <= 4096, "capacity quote: {}", quote.capacity_bytes);
        assert!(!std::mem::needs_drop::<SpecularCursor>());
    }
}
