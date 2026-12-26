//! 🎁️ Library bundles: several zone entries of the library set on every selected zone as one undo step.
//! `🔣️.json` names library entries only, so every value keeps the source its entry records.

use super::*;
use protocol::{ColdMutation as _, Mutation as _};

/// 🎁️ One bundle of library entries.
#[derive(Debug, FromValueDerive)]
pub struct Bundle {
    pub bundle: String,
    pub label: Text,
    pub items: Vec<String>,
}

impl Bundle {
    pub fn entries(&self) -> impl Iterator<Item = &'static library::Item> + '_ {
        self.items.iter().filter_map(|key| library::item(key))
    }

    /// 👪️ The families of which the bundle sets a zone's rows.
    fn zone_families(&self) -> Vec<&'static str> {
        let zoned = |object: &&library::Object| object.values.get("zoneId").and_then(DslValue::as_str) == Some("@zone");
        let mut families: Vec<&'static str> = self.entries().flat_map(|item| item.objects.iter().filter(zoned).map(|object| object.family.as_str())).collect();
        families.dedup();
        families
    }
}

#[derive(Debug, FromValueDerive)]
struct Table {
    bundles: Vec<Bundle>,
}

pub fn bundles() -> &'static [Bundle] {
    static BUNDLES: OnceLock<Table> = OnceLock::new();
    &BUNDLES.get_or_init(|| semio_framework_pack_json::from_json_str(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the energy bundles are valid")).bundles
}

/// 🎯️ The zones among `selection`, in selection order and without repeats.
pub fn selected_zones(view: &EnergyModelView<'_>, selection: &[String]) -> Vec<u32> {
    let mut zones: Vec<u32> = Vec::new();
    for id in selection.iter().filter_map(|id| id.trim().parse::<u32>().ok()) {
        if !zones.contains(&id) && ids(view, "zones").any(|zone| zone == id) {
            zones.push(id);
        }
    }
    zones
}

fn of_zone(view: &EnergyModelView<'_>, family: &str, zone: u32) -> Vec<Vec<(String, DslValue)>> {
    (0..count(view, family)).filter_map(|index| row(view, family, index)).filter(|row| number_of(row, "zone_id") == Some(zone)).collect()
}

/// 🫆️ What a zone holds in `families`, apart from ids and names.
fn held(view: &EnergyModelView<'_>, families: &[&str], zone: u32) -> Vec<Vec<Vec<(String, DslValue)>>> {
    families.iter().map(|family| of_zone(view, family, zone).into_iter().map(|row| row.into_iter().filter(|(field, _)| field != "id" && field != "name").collect()).collect()).collect()
}

/// ♻️ A scratch snapshot of the plan: however the plan ends, it is retired instead of dropped.
struct Scratch(std::mem::ManuallyDrop<EnergyModelSnapshot>);

impl Scratch {
    fn new(snapshot: EnergyModelSnapshot) -> Self {
        Self(std::mem::ManuallyDrop::new(snapshot))
    }
}

impl std::ops::Deref for Scratch {
    type Target = EnergyModelSnapshot;
    fn deref(&self) -> &EnergyModelSnapshot {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let snapshot = unsafe { std::mem::ManuallyDrop::take(&mut self.0) };
        snapshot.retire().expect("a scratch energy snapshot retires within its bridge budget");
    }
}

fn advance(working: &mut Scratch, steps: &[EnergyModelMutation]) -> Result<(), Refusal> {
    for step in steps {
        let (diff, _) = step.diff(&**working).into_parts();
        let next = protocol::apply_diff_cold(&diff, &**working);
        protocol::MutationDiff::<EnergyModelSnapshot>::retire_cold(diff);
        *working = Scratch::new(next.map_err(|error| Refusal::new(format!("The bundle does not apply: {error:?}"), format!("Das Paket lässt sich nicht anwenden: {error:?}")))?);
    }
    Ok(())
}

/// 📥️ The mutations replacing what the bundle covers in every selected zone; identical schedules are shared and a zone
/// that already holds exactly the bundle stays untouched.
pub fn apply(snapshot: &EnergyModelSnapshot, key: &str, selection: &[String], locale: Locale) -> Result<Vec<EnergyModelMutation>, Refusal> {
    let bundle = bundles().iter().find(|bundle| bundle.bundle == key).ok_or_else(|| unknown(key))?;
    let zones = selected_zones(&snapshot.model.read(), selection);
    if zones.is_empty() {
        return Err(Refusal::new("Select at least one zone.", "Mindestens eine Zone auswählen."));
    }
    let families = bundle.zone_families();
    let mut working = Scratch::new(snapshot.clone());
    let mut steps = Vec::new();
    for zone in zones {
        let mut next = Scratch::new((*working).clone());
        let mut own = Vec::new();
        for family in &families {
            let old: Vec<u32> = of_zone(&next.model.read(), family, zone).iter().filter_map(|row| number_of(row, "id")).collect();
            for id in old {
                let removal = delete(&next.model.read(), &id.to_string())?;
                advance(&mut next, &removal)?;
                own.extend(removal);
            }
        }
        for item in &bundle.items {
            let insertion = library::insert(&next.model.read(), item, &zone.to_string(), locale)?;
            advance(&mut next, &insertion)?;
            own.extend(insertion);
        }
        if held(&working.model.read(), &families, zone) != held(&next.model.read(), &families, zone) {
            working = next;
            steps.extend(own);
        }
    }
    if steps.is_empty() {
        return Err(Refusal::new("The selected zones already hold this bundle.", "Die ausgewählten Zonen enthalten dieses Paket bereits."));
    }
    Ok(steps)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
