//! 🧭️ The `setField` / `insertItem` / `removeItem` / `applyRemedy` vocabulary of the Din18599 editor: which value-tree path raises which concrete kind.

use semio_framework_value::{FromValue, ToValue};
use semio_s_plugin_norm_app_surface_live_core::{parse_path, IdRemoval, InsertItemRule, NormEdit, NormEditRules, PathSegment, SelectorKey, SetFieldArgument, SetFieldArgumentSource, SetFieldRule};
use crate::{change_stated_zero::ChangeStatedZero, remove_stated_zero::RemoveStatedZero, Din18599Mutation};
use semio_s_artifact_norm_din18599_model::{zero_paths, BuildingCategory, Din18599Snapshot, EnvelopeElement, ThermalZone};
use semio_s_plugin_norm_compliance::{stated_entry, statement_edit, StatementEdit, STATED_ZERO_FIELD};

/// 📚 Every path a Din18599 editor edit resolves, one rule per kind that sets, inserts or removes through it.
pub const EDIT_RULES: NormEditRules = NormEditRules {
    set_field_arguments: &[
        SetFieldArgument { path: "zones[].thermalMassClass", kind: "change-zone-thermal-mass", argument: "newCWirkWhM2k", source: SetFieldArgumentSource::Sibling("cWirkWhM2k") },
        SetFieldArgument { path: "zones[].cWirkWhM2k", kind: "change-zone-thermal-mass", argument: "newThermalMassClass", source: SetFieldArgumentSource::Sibling("thermalMassClass") },
    ],
    move_item: &[],
    set_field: &[
        SetFieldRule { path: "renewables", kind: "update-renewables", selectors: &[], value: "newRenewables" },
        SetFieldRule { path: "gegQpFactor", kind: "change-geg-qp-factor", selectors: &[], value: "newGegQpFactor" },
        SetFieldRule { path: "cooling", kind: "update-cooling", selectors: &[], value: "newCooling" },
        SetFieldRule { path: "airTreatmentEvidence", kind: "change-air-treatment-evidence", selectors: &[], value: "newAirTreatmentEvidence" },
        SetFieldRule { path: "thermalBridgeCorrection", kind: "change-thermal-bridge-correction", selectors: &[], value: "newThermalBridgeCorrection" },
        SetFieldRule { path: "deltaUWbWM2k", kind: "change-delta-u-wb", selectors: &[], value: "newDeltaUWbWM2k" },
        SetFieldRule { path: "elements[].uValueWM2k", kind: "change-element-u", selectors: &[SelectorKey::Id("elementId")], value: "newUValueWM2k" },
        SetFieldRule { path: "ventilation", kind: "update-ventilation", selectors: &[], value: "newVentilation" },
        SetFieldRule { path: "automationClass", kind: "change-automation-class", selectors: &[], value: "newAutomationClass" },
        SetFieldRule { path: "buildingCategory", kind: "change-building-category", selectors: &[], value: "newBuildingCategory" },
        SetFieldRule { path: "useClass", kind: "change-use-class", selectors: &[], value: "newUseClass" },
        SetFieldRule { path: "lighting", kind: "update-lighting", selectors: &[], value: "newLighting" },
        SetFieldRule { path: "netFloorAreaM2", kind: "change-net-floor-area-m2", selectors: &[], value: "newNetFloorAreaM2" },
        SetFieldRule { path: "heatedVolumeM3", kind: "change-heated-volume-m3", selectors: &[], value: "newHeatedVolumeM3" },
        SetFieldRule { path: "heating", kind: "specify-heating-system", selectors: &[], value: "newHeating" },
        SetFieldRule { path: "dhw", kind: "specify-dhw-system", selectors: &[], value: "newDhw" },
        SetFieldRule { path: "method", kind: "change-method", selectors: &[], value: "newMethod" },
        SetFieldRule { path: "constructionState", kind: "change-construction-state", selectors: &[], value: "newConstructionState" },
        SetFieldRule { path: "attachment", kind: "change-attachment", selectors: &[], value: "newAttachment" },
        SetFieldRule { path: "climate", kind: "update-climate", selectors: &[], value: "newClimate" },
        SetFieldRule { path: "zones[].labelEn", kind: "change-zone-label-en", selectors: &[SelectorKey::Id("zoneId")], value: "newLabelEn" },
        SetFieldRule { path: "zones[].labelDe", kind: "change-zone-label-de", selectors: &[SelectorKey::Id("zoneId")], value: "newLabelDe" },
        SetFieldRule { path: "zones[].usageProfile", kind: "change-zone-usage-profile", selectors: &[SelectorKey::Id("zoneId")], value: "newUsageProfile" },
        SetFieldRule { path: "zones[].fanSchedule", kind: "change-zone-fan-schedule", selectors: &[SelectorKey::Id("zoneId")], value: "newFanSchedule" },
        SetFieldRule { path: "zones[].occupancyProfile", kind: "change-zone-occupancy-profile", selectors: &[SelectorKey::Id("zoneId")], value: "newOccupancyProfile" },
        SetFieldRule { path: "zones[].facadeDaylight", kind: "change-zone-facade-daylight", selectors: &[SelectorKey::Id("zoneId")], value: "newFacadeDaylight" },
        SetFieldRule { path: "zones[].lightingRoomIndex", kind: "change-zone-lighting-room-index", selectors: &[SelectorKey::Id("zoneId")], value: "newLightingRoomIndex" },
        SetFieldRule { path: "zones[].occupants", kind: "change-zone-occupants", selectors: &[SelectorKey::Id("zoneId")], value: "newOccupants" },
        SetFieldRule { path: "zones[].areaM2", kind: "change-zone-area-m2", selectors: &[SelectorKey::Id("zoneId")], value: "newAreaM2" },
        SetFieldRule { path: "zones[].volumeM3", kind: "change-zone-volume-m3", selectors: &[SelectorKey::Id("zoneId")], value: "newVolumeM3" },
        SetFieldRule { path: "zones[].thetaIHeatC", kind: "change-zone-theta-i-heat-c", selectors: &[SelectorKey::Id("zoneId")], value: "newThetaIHeatC" },
        SetFieldRule { path: "zones[].thetaICoolC", kind: "change-zone-theta-i-cool-c", selectors: &[SelectorKey::Id("zoneId")], value: "newThetaICoolC" },
        SetFieldRule { path: "zones[].internalGainsWM2", kind: "change-zone-internal-gains-wm2", selectors: &[SelectorKey::Id("zoneId")], value: "newInternalGainsWM2" },
        SetFieldRule { path: "zones[].lightingPowerWM2", kind: "change-zone-lighting-power-wm2", selectors: &[SelectorKey::Id("zoneId")], value: "newLightingPowerWM2" },
        SetFieldRule { path: "zones[].thermalMassClass", kind: "change-zone-thermal-mass", selectors: &[SelectorKey::Id("zoneId")], value: "newThermalMassClass" },
        SetFieldRule { path: "zones[].cWirkWhM2k", kind: "change-zone-thermal-mass", selectors: &[SelectorKey::Id("zoneId")], value: "newCWirkWhM2k" },
        SetFieldRule { path: "elements[].labelEn", kind: "change-element-label-en", selectors: &[SelectorKey::Id("elementId")], value: "newLabelEn" },
        SetFieldRule { path: "elements[].labelDe", kind: "change-element-label-de", selectors: &[SelectorKey::Id("elementId")], value: "newLabelDe" },
        SetFieldRule { path: "elements[].kind", kind: "change-element-kind", selectors: &[SelectorKey::Id("elementId")], value: "newKind" },
        SetFieldRule { path: "elements[].zoneId", kind: "change-element-zone-id", selectors: &[SelectorKey::Id("elementId")], value: "newZoneId" },
        SetFieldRule { path: "elements[].areaM2", kind: "change-element-area-m2", selectors: &[SelectorKey::Id("elementId")], value: "newAreaM2" },
        SetFieldRule { path: "elements[].orientationDeg", kind: "change-element-orientation-deg", selectors: &[SelectorKey::Id("elementId")], value: "newOrientationDeg" },
        SetFieldRule { path: "elements[].tiltDeg", kind: "change-element-tilt-deg", selectors: &[SelectorKey::Id("elementId")], value: "newTiltDeg" },
        SetFieldRule { path: "elements[].gValue", kind: "change-element-g-value", selectors: &[SelectorKey::Id("elementId")], value: "newGValue" },
        SetFieldRule { path: "elements[].fc", kind: "change-element-fc", selectors: &[SelectorKey::Id("elementId")], value: "newFc" },
        SetFieldRule { path: "elements[].transparentAreaRatio", kind: "change-element-transparent-area-ratio", selectors: &[SelectorKey::Id("elementId")], value: "newTransparentAreaRatio" },
        SetFieldRule { path: "elements[].adjacency", kind: "change-element-adjacency", selectors: &[SelectorKey::Id("elementId")], value: "newAdjacency" },
    ],
    insert_item: &[
        InsertItemRule { path: "zones", kind: "insert-zone", selectors: &[], index: "index", item: "zone" },
        InsertItemRule { path: "elements", kind: "insert-element", selectors: &[], index: "index", item: "element" },
    ],
    remove_item: &[],
};

/// 🆔️ Every collection of this family removed by row id.
pub const ID_REMOVALS: &[IdRemoval] = &[
    IdRemoval { path: "zones", kind: "remove-zone", selectors: &[], id: "id" },
    IdRemoval { path: "elements", kind: "remove-element", selectors: &[], id: "id" },
];

fn fresh_id(prefix: &str, taken: &[&str]) -> String {
    (1..).map(|n| format!("{prefix}-{n}")).find(|id| !taken.contains(&id.as_str())).unwrap_or_default()
}

fn new_zone(document: &Din18599Snapshot, given: Option<&semio_framework_value::DslValue>) -> Result<ThermalZone, String> {
    let mut zone = match given {
        Some(value) => ThermalZone::from_value(value.clone()).map_err(|error| format!("{error:?}"))?,
        None => document.zones.last().cloned().ok_or("the document has no zone to copy")?,
    };
    if given.is_none() {
        zone.facade_daylight = None;
        zone.lighting_room_index = None;
    }
    if zone.id.is_empty() || document.zones.iter().any(|z| z.id == zone.id) {
        zone.id = fresh_id("zone", &document.zones.iter().map(|z| z.id.as_str()).collect::<Vec<_>>());
        zone.label_en = format!("Zone {}", zone.id);
        zone.label_de = format!("Zone {}", zone.id);
    }
    Ok(zone)
}

fn new_element(document: &Din18599Snapshot, given: Option<&semio_framework_value::DslValue>) -> Result<EnvelopeElement, String> {
    let mut element = match given {
        Some(value) => EnvelopeElement::from_value(value.clone()).map_err(|error| format!("{error:?}"))?,
        None => document.elements.last().cloned().ok_or("the document has no envelope element to copy")?,
    };
    if element.id.is_empty() || document.elements.iter().any(|e| e.id == element.id) {
        element.id = fresh_id("element", &document.elements.iter().map(|e| e.id.as_str()).collect::<Vec<_>>());
        element.label_en = format!("Element {}", element.id);
        element.label_de = format!("Bauteil {}", element.id);
    }
    if !document.zones.iter().any(|z| z.id == element.zone_id) {
        element.zone_id = document.zones.first().map(|z| z.id.clone()).ok_or("the document has no zone to attach the element to")?;
    }
    Ok(element)
}

fn selected_id(segments: &[PathSegment], ids: &[&str], index: usize) -> Result<String, String> {
    match segments.last() {
        Some(PathSegment::Id(id)) => Ok(id.clone()),
        Some(PathSegment::Index(at)) => ids.get(*at).map(|id| (*id).to_string()).ok_or_else(|| format!("no row at {at}")),
        _ => ids.get(index).map(|id| (*id).to_string()).ok_or_else(|| format!("no row at {index}")),
    }
}

fn removal(document: &Din18599Snapshot, collection: &str, id: &str) -> Result<Vec<Din18599Mutation>, String> {
    EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, &NormEdit::RemoveItem { path: format!("{collection}[id={id}]"), index: 0 })
}

/// ➕➖ Row edits that need more than the declared rule: an insert without a row copies the last row under a fresh id (the clamp keeps the position inside the list), and removing a zone first removes the envelope elements standing on it, as separate events of the same transaction.
fn collection_edit(document: &Din18599Snapshot, edit: &NormEdit) -> Option<Result<Vec<Din18599Mutation>, String>> {
    let path = match edit {
        NormEdit::InsertItem { path, .. } | NormEdit::RemoveItem { path, .. } => path,
        _ => return None,
    };
    let segments = parse_path(path).ok()?;
    let Some(PathSegment::Field(collection)) = segments.first() else { return None };
    match (edit, collection.as_str(), segments.len()) {
        (NormEdit::InsertItem { index, value, .. }, "zones", 1) => Some(new_zone(document, value.as_ref()).and_then(|zone| EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, &NormEdit::InsertItem { path: "zones".into(), index: (*index).min(document.zones.len()), value: Some(zone.to_value()) }))),
        (NormEdit::InsertItem { index, value, .. }, "elements", 1) => Some(new_element(document, value.as_ref()).and_then(|element| EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, &NormEdit::InsertItem { path: "elements".into(), index: (*index).min(document.elements.len()), value: Some(element.to_value()) }))),
        (NormEdit::RemoveItem { index, .. }, "zones", 1 | 2) => Some(selected_id(&segments, &document.zones.iter().map(|z| z.id.as_str()).collect::<Vec<_>>(), *index).and_then(|zone| {
            let mut out = Vec::new();
            for element in document.elements.iter().filter(|e| e.zone_id == zone) {
                out.extend(removal(document, "elements", &element.id)?);
            }
            out.extend(removal(document, "zones", &zone)?);
            Ok(out)
        })),
        _ => None,
    }
}

/// 0️⃣ States that the 0 of an entry is meant, or withdraws the statement: `<entry>.statedZero` set to the reason, to blank text or to null, or the row removed from `statedZeros`.
fn statement_steps(document: &Din18599Snapshot, edit: &NormEdit) -> Option<Result<Vec<Din18599Mutation>, String>> {
    let withdraw = |path: String| Din18599Mutation::RemoveStatedZero(RemoveStatedZero { path });
    match edit {
        NormEdit::SetField { path, value } => {
            path.strip_suffix(STATED_ZERO_FIELD)?;
            let edit = statement_edit(path, value, document.stated(), document.zero_paths(), &document.zero_entries())?;
            Some(edit.map_err(|refusal| format!("{} / {}", refusal.en, refusal.de)).map(|edit| {
                vec![match edit {
                    StatementEdit::State(statement) => Din18599Mutation::ChangeStatedZero(ChangeStatedZero { path: statement.path, new_reason: statement.reason }),
                    StatementEdit::Withdraw(path) => withdraw(path),
                }]
            }))
        }
        NormEdit::RemoveItem { path, index } if path == "statedZeros" => Some(document.stated().get(*index).map(|statement| vec![withdraw(statement.path.clone())]).ok_or_else(|| "unknown stated zero".into())),
        _ => None,
    }
}

/// 🖊️ Whether `path` has an editor setter: a leaf of [`EDIT_RULES`] or the statement of an entry that can be 0.
pub fn can_set_field(path: &str) -> bool {
    if path.ends_with(STATED_ZERO_FIELD) {
        return stated_entry(zero_paths(BuildingCategory::NonResidential), path).is_some();
    }
    EDIT_RULES.can_set_field(path)
}

/// ➖️ Whether `path` has an editor removal: a row of [`EDIT_RULES`] or [`ID_REMOVALS`], or a stated zero.
pub fn can_remove_item(path: &str) -> bool {
    path == "statedZeros" || EDIT_RULES.can_remove_item(path, ID_REMOVALS.iter().map(|rule| rule.path))
}

/// 🎯️ Resolves an editor edit into concrete kind mutations: stated zeros through [`statement_steps`], row edits through [`collection_edit`], every other path through [`EDIT_RULES`].
pub fn resolve_edit(document: &Din18599Snapshot, edit: &NormEdit) -> Result<Vec<Din18599Mutation>, String> {
    if let Some(steps) = statement_steps(document, edit) {
        return steps;
    }
    if let NormEdit::SetField { path, value } = edit {
        if path == "renewables.windProduction" {
            let mut renewables = document.renewables.clone();
            renewables.wind_production = Option::<semio_s_artifact_norm_din18599_model::WindProductionEvidence>::from_value(value.clone()).map_err(|error| format!("{error:?}"))?;
            return EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, &NormEdit::SetField { path: "renewables".into(), value: renewables.to_value() });
        }
        if path == "renewables.pvMonthly" {
            let mut renewables = document.renewables.clone();
            renewables.pv_monthly = Option::<semio_s_artifact_norm_din18599_model::PvMonthlyEvidence>::from_value(value.clone()).map_err(|error| format!("{error:?}"))?;
            return EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, &NormEdit::SetField { path: "renewables".into(), value: renewables.to_value() });
        }
        if path == "renewables.heatLedCogeneration" {
            let mut renewables = document.renewables.clone();
            renewables.heat_led_cogeneration = Option::<semio_s_artifact_norm_din18599_model::HeatLedCogenerationEvidence>::from_value(value.clone()).map_err(|error| format!("{error:?}"))?;
            return EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, &NormEdit::SetField { path: "renewables".into(), value: renewables.to_value() });
        }
    }
    if let NormEdit::SetField { path, value: semio_framework_value::DslValue::String(value) } = edit {
        if value == "none" && matches!(parse_path(path).as_deref(), Ok([PathSegment::Field(collection), _, PathSegment::Field(field)]) if collection == "zones" && field == "occupancyProfile") {
            return EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, &NormEdit::SetField { path: path.clone(), value: semio_framework_value::DslValue::Null });
        }
        if value == "generic" && matches!(parse_path(path).as_deref(), Ok([PathSegment::Field(collection), _, PathSegment::Field(field)]) if collection == "zones" && field == "fanSchedule") {
            return EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, &NormEdit::SetField { path: path.clone(), value: semio_framework_value::DslValue::Null });
        }
    }
    collection_edit(document, edit).unwrap_or_else(|| EDIT_RULES.resolve_with_id_removals(ID_REMOVALS, document, edit))
}
