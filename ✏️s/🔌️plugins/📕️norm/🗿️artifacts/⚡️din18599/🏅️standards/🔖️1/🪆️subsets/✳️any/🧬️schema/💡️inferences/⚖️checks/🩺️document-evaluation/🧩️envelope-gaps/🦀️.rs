//! 🧩️ Entries that would let a building stay within an envelope limit it does not meet: missing components, a slab without its edge, a low setpoint or a category that contradicts the use. They withhold a pass and never cause a failure. See [`super`].

use super::*;
use semio_s_artifact_norm_din18599_model::{Attachment, OccupancyProfile};

/// 🌐️ The least surface in m² that encloses a volume in m³, that of the sphere (isoperimetric inequality).
pub fn least_enclosing_area_m2(volume_m3: f64) -> f64 {
    (36.0 * std::f64::consts::PI).cbrt() * volume_m3.powf(2.0 / 3.0)
}

/// ⭕️ The least area in m² of the 5 m edge strip around an inner slab area in m² (Brunn-Minkowski inequality).
pub fn least_slab_edge_m2(interior_m2: f64) -> f64 {
    10.0 * (std::f64::consts::PI * interior_m2).sqrt() + 25.0 * std::f64::consts::PI
}

/// 🏷️ The names of zones in both languages, the id where a label is empty.
pub(super) fn zone_names<'a>(zones: impl IntoIterator<Item = &'a ThermalZone>) -> LocalizedCopy {
    let name = |label: &str, id: &str| if label.is_empty() { id.to_owned() } else { label.to_owned() };
    let (en, de): (Vec<_>, Vec<_>) = zones.into_iter().map(|zone| (name(&zone.label_en, &zone.id), name(&zone.label_de, &zone.id))).unzip();
    copy(&en.join(", "), &de.join(", "))
}

fn closes_above(e: &EnvelopeElement) -> bool {
    matches!((e.kind, e.adjacency), (ElementKind::Roof | ElementKind::RoofGlazing | ElementKind::RoofDome | ElementKind::RoofWindow | ElementKind::RooflightStrip, _) | (ElementKind::Wall | ElementKind::Floor, Adjacency::UnheatedAttic) | (ElementKind::Floor, Adjacency::Heated))
}

fn closes_below(e: &EnvelopeElement) -> bool {
    matches!(e.kind, ElementKind::GroundSlabPerimeter | ElementKind::GroundSlabInterior) || (e.kind == ElementKind::Floor && e.adjacency != Adjacency::UnheatedAttic)
}

fn closes_sideways(e: &EnvelopeElement) -> bool {
    matches!(e.kind, ElementKind::Wall | ElementKind::CurtainWall | ElementKind::Window | ElementKind::GlazedDoor)
}

/// 📏️ Own assumption: heated floor area has a mean clear height of at least 2 m, so an understated volume does not hide missing components.
const LEAST_MEAN_HEIGHT_M: f64 = 2.0;

/// 📦️ The recorded components cannot surround the heated volume, nor the volume the net floor area needs. A detached building has no heated neighbour, so only its exterior components count.
fn open_volume(doc: &Din18599Snapshot) -> Option<LocalizedCopy> {
    let around: Vec<_> = doc.elements.iter().filter(|e| doc.attachment != Attachment::Detached || e.adjacency != Adjacency::Heated).collect();
    let sides: [(fn(&EnvelopeElement) -> bool, &str, &str); 3] = [(closes_above, "roof or ceiling", "Dach oder Decke"), (closes_below, "floor", "Boden"), (closes_sideways, "wall", "Wand")];
    let (en, de): (Vec<_>, Vec<_>) = sides.into_iter().filter(|(closes, ..)| !around.iter().any(|e| closes(e))).map(|(_, en, de)| (en, de)).unzip();
    if !en.is_empty() {
        return Some(copy(
            &format!("These parts of the envelope are not recorded: {}. Record them, also those to heated neighbours.", en.join(", ")),
            &format!("Diese Teile der Hülle sind nicht erfasst: {}. Sie sind zu erfassen, auch die zu beheizten Nachbarn.", de.join(", ")),
        ));
    }
    let (area, least) = (around.iter().map(|e| e.area_m2).sum::<f64>(), least_enclosing_area_m2(doc.heated_volume_m3.max(LEAST_MEAN_HEIGHT_M * doc.net_floor_area_m2)));
    (area < least).then(|| {
        let german = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}"));
        copy(
            &format!("The recorded components (elements) have {area:.1} m². The heated volume (heatedVolumeM3) of {:.1} m³ and the net floor area (netFloorAreaM2) of {:.1} m² need at least {least:.1} m² around them. Record the missing components, also those to heated neighbours.", doc.heated_volume_m3, doc.net_floor_area_m2),
            &format!("Die erfassten Bauteile (elements) haben {} m². Das beheizte Volumen (heatedVolumeM3) von {} m³ und die Nettogrundfläche (netFloorAreaM2) von {} m² brauchen mindestens {} m² Hüllfläche. Fehlende Bauteile erfassen, auch die zu beheizten Nachbarn.", german(area), german(doc.heated_volume_m3), german(doc.net_floor_area_m2), german(least)),
        )
    })
}

fn bare_zones(doc: &Din18599Snapshot) -> Option<LocalizedCopy> {
    let bare: Vec<_> = doc.zones.iter().filter(|zone| !(zone.theta_i_heat_c < 12.0) && !doc.elements.iter().any(|e| e.zone_id == zone.id)).collect();
    (!bare.is_empty()).then(|| {
        let names = zone_names(bare);
        copy(
            &format!("No component is recorded for these heated zones: {}. Record their components; an inner zone gets the components to its heated neighbours.", names.en),
            &format!("Für diese beheizten Zonen ist kein Bauteil erfasst: {}. Deren Bauteile erfassen; eine innen liegende Zone erhält die Bauteile zu den beheizten Nachbarzonen.", names.de),
        )
    })
}

/// 🏘️ The zones contradict the building category, so the other envelope limit may apply. A recorded occupancy profile explains a zone that only borrows the residential usage.
fn contradicting_category(doc: &Din18599Snapshot) -> Option<LocalizedCopy> {
    let home = doc.building_category == BuildingCategory::Residential;
    let (dwelling, other): (Vec<&ThermalZone>, Vec<&ThermalZone>) = doc.zones.iter().partition(|zone| zone.usage_profile == UsageProfile::WFH && (home || zone.occupancy_profile.is_none()));
    let area = |zones: &[&ThermalZone]| zones.iter().map(|zone| zone.area_m2).sum::<f64>();
    let (against, rest) = if home { (other, dwelling) } else { (dwelling, other) };
    if !(area(&against) > area(&rest)) {
        return None;
    }
    let names = zone_names(against);
    Some(if home {
        copy(
            &format!("The building category (buildingCategory) is residential, but the usage profile (usageProfile) of most of the area is not: {}. Other limits apply to non-residential buildings. Correct one of the two.", names.en),
            &format!("Die Gebäudekategorie (buildingCategory) ist Wohngebäude, das Nutzungsprofil (usageProfile) des größten Teils der Fläche aber nicht Wohnen: {}. Für Nichtwohngebäude gelten andere Grenzwerte. Eine der beiden Angaben berichtigen.", names.de),
        )
    } else {
        copy(
            &format!("The building category (buildingCategory) is non-residential, but the usage profile (usageProfile) of most of the area is residential: {}. Other limits apply to residential buildings. Correct one of the two.", names.en),
            &format!("Die Gebäudekategorie (buildingCategory) ist Nichtwohngebäude, das Nutzungsprofil (usageProfile) des größten Teils der Fläche aber Wohnen: {}. Für Wohngebäude gelten andere Grenzwerte. Eine der beiden Angaben berichtigen.", names.de),
        )
    })
}

/// 🚧️ Why a value within an envelope limit does not decide.
pub(super) fn withheld_pass(doc: &Din18599Snapshot) -> Option<LocalizedCopy> {
    open_volume(doc).or_else(|| bare_zones(doc)).or_else(|| contradicting_category(doc))
}

/// 🌡️ A setpoint below 19 °C in a zone whose usage is heated to at least 19 °C, without an occupancy profile that explains it.
fn low_setpoint(zone: &ThermalZone) -> bool {
    zone.theta_i_heat_c < 19.0 && matches!(zone.occupancy_profile, None | Some(OccupancyProfile::IndividualOffice2018 | OccupancyProfile::GroupOffice2018 | OccupancyProfile::OpenPlanOffice2018 | OccupancyProfile::MeetingAndSeminar2018 | OccupancyProfile::SchoolClassroom2018))
}

fn low_setpoint_copy(zones: Vec<&ThermalZone>) -> LocalizedCopy {
    let listed: Vec<LocalizedCopy> = zones.into_iter().map(|zone| {
        let (name, profile, entered) = (zone_names([zone]), profile_name(zone.usage_profile), zone.theta_i_heat_c);
        copy(&format!("{} ({entered} °C, {})", name.en, profile.en), &format!("{} ({} °C, {})", name.de, semio_s_plugin_norm_compliance::german_number(entered), profile.de))
    }).collect();
    let list = |pick: fn(&LocalizedCopy) -> &str| listed.iter().map(pick).collect::<Vec<_>>().join(", ");
    copy(
        &format!("The heating setpoint (thetaIHeatC) relaxes the envelope limits, but the usage profile (usageProfile) normally asks for at least 19 °C: {}. Correct the setpoint or record the occupancy profile (occupancyProfile) that explains it.", list(|c| c.en.as_str())),
        &format!("Die Heizsolltemperatur (thetaIHeatC) lockert die Anforderungen an die Hülle, das Nutzungsprofil (usageProfile) verlangt aber üblicherweise mindestens 19 °C: {}. Die Temperatur berichtigen oder das Nutzungszeitprofil (occupancyProfile) erfassen, das sie erklärt.", list(|c| c.de.as_str())),
    )
}

/// 🏢️ Why a mean of Annex 3 within its limit does not decide: a doubt about the whole envelope, a reduced limit the use contradicts, or a slab without its edge.
pub(super) fn withheld_group_pass(doc: &Din18599Snapshot, group: &Annex3EnvelopeGroup<'_>, mean: f64) -> Option<LocalizedCopy> {
    withheld_pass(doc).or_else(|| {
        let zones: Vec<_> = doc.zones.iter().filter(|zone| zone.theta_i_heat_c == group.setpoint_c && low_setpoint(zone) && group.elements.iter().any(|e| e.zone_id == zone.id)).collect();
        (!zones.is_empty() && annex3_limit(group.class, 19.0).is_some_and(|limit| !within_limit(mean / limit))).then(|| low_setpoint_copy(zones))
    }).or_else(|| if group.class == Annex3EnvelopeClass::Opaque { slab_without_edge(doc) } else { None })
}

/// ❄️ Exterior components drop out of Annex 3 because their zone is set below 12 °C against its use.
pub(super) fn dropped_by_setpoint(doc: &Din18599Snapshot) -> Option<LocalizedCopy> {
    let zones: Vec<_> = doc.zones.iter().filter(|zone| zone.theta_i_heat_c < 12.0 && low_setpoint(zone) && doc.elements.iter().any(|e| e.zone_id == zone.id && e.adjacency != Adjacency::Heated)).collect();
    (!zones.is_empty()).then(|| low_setpoint_copy(zones))
}

/// ⭕️ Interior slab parts begin 5 m from the outside edge, so an edge strip surrounds them; without it the U-value of the slab is never assessed.
pub(super) fn slab_without_edge(doc: &Din18599Snapshot) -> Option<LocalizedCopy> {
    let area = |kind: ElementKind| doc.elements.iter().filter(|e| e.kind == kind && e.adjacency == Adjacency::Ground).map(|e| e.area_m2).sum::<f64>();
    let (interior, edge) = (area(ElementKind::GroundSlabInterior), area(ElementKind::GroundSlabPerimeter));
    let least = if doc.attachment == Attachment::Detached { least_slab_edge_m2(interior) } else { 0.0 };
    (interior > 0.0 && (edge <= 0.0 || edge < least)).then(|| {
        let german = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}"));
        copy(
            &format!("The interior slab parts have {interior:.1} m², the edge parts {edge:.1} m². Interior parts begin 5 m from the outside edge, so edge parts surround them. Divide the slab again."),
            &format!("Die inneren Bodenplattenbereiche haben {} m², die Randbereiche {} m². Innere Bereiche beginnen erst 5 m vom äußeren Rand, daher umgeben sie Randbereiche. Die Bodenplatte neu aufteilen.", german(interior), german(edge)),
        )
    })
}
