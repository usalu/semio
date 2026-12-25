"""Writes the new, unmounted mutation leaves of the zone unit, hot water, plant and air inputs.

Every leaf gets its payload schema (schema first) and descriptor. The three hot water scalar leaves whose rules are
plain schema bounds also get their Rust payload, diff, inverse, reference semantics and tests; the other leaves need
native producers that do not exist yet. Existing files are never touched. Run from the repository root.
"""

import json
import pathlib

SUBSET = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
MUTATIONS = f"{SUBSET}/🧬️schema/🧬️mutations"
FIRST_TAG, FIRST_PROTO = 340, 970


def text(en, de):
    return {"en": en, "de": de}


def ui(en, de, widget="stepper", role="value", unit=None, ref=None, options=None):
    out = {"widget": widget, "role": role, "label": text(en, de)}
    if unit:
        out["unit"] = unit
    if ref:
        out["ref"] = {"kind": ref}
    if options:
        out["options"] = options
    return out


def number(en, de, unit=None, **bounds):
    return {"type": "number", **bounds, "x-semio-ui": ui(en, de, unit=unit)}


def nullable(en, de, **bounds):
    return {"type": ["number", "null"], **bounds, "x-semio-ui": ui(en, de)}


def integer(en, de, role="value", ref=None):
    return {"type": "integer", "minimum": 0, "x-semio-ui": ui(en, de, "reference" if ref else "stepper", role, ref=ref)}


def optional_ref(en, de, ref):
    return {"type": ["integer", "null"], "minimum": 0, "x-semio-ui": ui(en, de, "reference", ref=ref)}


def boolean(en, de):
    return {"type": "boolean", "x-semio-ui": ui(en, de, "toggle")}


def string(en, de):
    return {"type": "string", "x-semio-ui": ui(en, de, "text")}


def choice(en, de, options):
    return {"type": "string", "enum": [key for key, _, _ in options], "x-semio-ui": ui(en, de, "select", options={key: text(a, b) for key, a, b in options})}


def array(en, de, items, length=None):
    out = {"type": "array", "items": items, "x-semio-ui": ui(en, de, "list")}
    if length:
        out.update(minItems=length, maxItems=length)
    return out


def curve(en, de, length):
    return array(en, de, {"type": "number"}, length)


NONNEGATIVE, UNIT_INTERVAL, POSITIVE = {"minimum": 0}, {"minimum": 0, "maximum": 1}, {"exclusiveMinimum": 0}
SOURCES = [("Electricity", "Electricity", "Strom"), ("NaturalGas", "Natural gas", "Erdgas"), ("HeatPump", "Heat pump", "Wärmepumpe")]

ZONE_DESIGN = {
    "id": integer("Zone equipment", "Zonengerät", "target", "zoneEquipment"),
    "designKind": choice("Design", "Auslegung", [("Baseboard", "Baseboard", "Sockelheizung"), ("ForcedAir", "Forced air", "Umluftgerät")]),
    "source": choice("Heat source", "Wärmeerzeugung", SOURCES),
    "heating": boolean("Heating coil", "Heizregister"),
    "cooling": boolean("Cooling coil", "Kühlregister"),
    "continuousFan": boolean("Fan runs continuously", "Ventilator läuft dauernd"),
    "efficiency": number("Efficiency or heating COP", "Wirkungsgrad oder Heiz-Leistungszahl", minimum=0),
    "coolingCop": number("Cooling COP", "Kälte-Leistungszahl", minimum=0),
    "sensibleHeatRatio": number("Sensible heat ratio", "Sensibler Wärmeanteil", **UNIT_INTERVAL),
    "fanFlowM3S": number("Fan air flow", "Ventilatorvolumenstrom", "m³/s", **NONNEGATIVE),
    "fanPressurePa": number("Fan pressure rise", "Ventilatordruckerhöhung", "Pa", **NONNEGATIVE),
    "fanEfficiency": number("Fan efficiency", "Ventilatorwirkungsgrad", **UNIT_INTERVAL),
    "outdoorAirM3S": number("Outdoor air flow", "Außenluftvolumenstrom", "m³/s", **NONNEGATIVE),
}

PLANT_DESIGN = {
    "designKind": choice("Equipment kind", "Erzeugerart", [("Boiler", "Boiler", "Kessel"), ("Chiller", "Chiller", "Kältemaschine"), ("HeatPump", "Heat pump", "Wärmepumpe")]),
    "fuel": choice("Boiler fuel", "Kesselbrennstoff", [("NaturalGas", "Natural gas", "Erdgas"), ("Electricity", "Electricity", "Strom"), ("OtherFuel", "Other fuel", "Sonstiger Brennstoff")]),
    "capacityW": number("Nominal capacity", "Nennleistung", "W", **POSITIVE),
    "nominalEfficiency": number("Boiler nominal efficiency", "Kessel-Nennwirkungsgrad", minimum=0, maximum=1.1),
    "referenceCop": number("Reference COP", "Referenz-Leistungszahl", minimum=0),
    "minPartLoadRatio": number("Minimum part load ratio", "Minimales Teillastverhältnis", **UNIT_INTERVAL),
    "minUnloadRatio": number("Minimum unloading ratio", "Minimales Entlastungsverhältnis", **UNIT_INTERVAL),
    "efficiencyCurve": curve("Boiler efficiency curve", "Kessel-Wirkungsgradkurve", 4),
    "capacityCurve": curve("Capacity curve over temperatures", "Leistungskurve über die Temperaturen", 6),
    "eirTemperatureCurve": curve("Input ratio curve over temperatures", "Aufnahmekurve über die Temperaturen", 6),
    "eirPartLoadCurve": curve("Input ratio curve over part load", "Aufnahmekurve über die Teillast", 3),
    "sourceTemperatureMinC": number("Lowest source air temperature", "Niedrigste Quellenlufttemperatur", "°C"),
    "sourceTemperatureMaxC": number("Highest source air temperature", "Höchste Quellenlufttemperatur", "°C"),
}

AIR_DESIGN = {
    "airLoopId": integer("Air loop", "Luftkreis", ref="airLoop"),
    "availabilityScheduleId": integer("Availability schedule", "Verfügbarkeitszeitplan", ref="schedule"),
    "setpointManagerId": integer("Setpoint manager", "Sollwertregler", ref="setpointManager"),
    "minimumSupplyTemperatureC": number("Lowest supply air temperature", "Niedrigste Zulufttemperatur", "°C"),
    "maximumSupplyTemperatureC": number("Highest supply air temperature", "Höchste Zulufttemperatur", "°C"),
    "fanPressurePa": number("Fan pressure rise", "Ventilatordruckerhöhung", "Pa", **NONNEGATIVE),
    "fanEfficiency": number("Fan total efficiency", "Ventilatorgesamtwirkungsgrad", exclusiveMinimum=0, maximum=1),
    "heating": boolean("Central heating coil", "Zentrales Heizregister"),
    "heatingSource": choice("Heating source", "Wärmeerzeugung", SOURCES),
    "heatingEfficiency": number("Heating efficiency or COP", "Heizwirkungsgrad oder Leistungszahl", minimum=0),
    "heatingCapacityW": number("Heating capacity", "Heizleistung", "W", **NONNEGATIVE),
    "cooling": boolean("Cooling coil", "Kühlregister"),
    "coolingCapacityW": number("Cooling capacity", "Kühlleistung", "W", **NONNEGATIVE),
    "coolingCop": number("Cooling COP", "Kälte-Leistungszahl", minimum=0),
    "sensibleHeatRatio": number("Sensible heat ratio", "Sensibler Wärmeanteil", **UNIT_INTERVAL),
    "economizer": choice("Economizer control", "Freikühlregelung", [("None", "None", "Keine"), ("DifferentialDryBulb", "Differential dry bulb", "Temperaturdifferenz"), ("DifferentialEnthalpy", "Differential enthalpy", "Enthalpiedifferenz"), ("FixedDryBulb", "Fixed dry bulb", "Feste Außentemperatur")]),
    "economizerLockoutC": number("Economizer lockout temperature", "Sperrtemperatur der Freikühlung", "°C"),
    "heatRecoveryEffectiveness": nullable("Heat recovery effectiveness", "Wärmerückgewinnungsgrad", exclusiveMinimum=0, maximum=0.95),
    "terminalZoneIds": array("Terminal zones", "Endzonen", {"type": "integer", "minimum": 0}),
    "terminalSupplyFlowM3S": array("Terminal supply flows", "Zuluftströme je Zone", {"type": "number", "exclusiveMinimum": 0}),
    "terminalReheatSource": array("Reheat source per terminal", "Nacherhitzerquelle je Zone", {"type": "string", "enum": [key for key, _, _ in SOURCES]}),
    "terminalReheatEfficiency": array("Reheat efficiency per terminal", "Nacherhitzerwirkungsgrad je Zone", {"type": "number", "minimum": 0}),
    "terminalReheatCapacityW": array("Reheat capacity per terminal (0: none)", "Nacherhitzerleistung je Zone (0: keiner)", {"type": "number", "minimum": 0}),
}

PUMP = {
    "loopId": integer("Plant loop", "Anlagenkreis", "target", "plantLoop"),
    "headPa": number("Pump head", "Förderdruck", "Pa", **POSITIVE),
    "totalEfficiency": number("Total efficiency (motor and impeller)", "Gesamtwirkungsgrad (Motor und Laufrad)", minimum=0.1, maximum=1),
    "partLoadCurve": curve("Power curve over flow ratio", "Leistungskurve über den Massenstromanteil", 4),
}
CONNECTION = {
    "equipmentId": integer("Zone equipment", "Zonengerät", "target", "zoneEquipment"),
    "heatingLoopId": optional_ref("Heating loop", "Heizkreis", "plantLoop"),
    "coolingLoopId": optional_ref("Cooling loop", "Kühlkreis", "plantLoop"),
}


def only(source, *keys):
    return {key: source[key] for key in keys}


def shw_scalar(field, spec, noun):
    return {"id": integer("Hot water system", "Warmwassersystem", "target", "serviceHotWaterSystem"), field: spec}


INDEX = integer("Position", "Position", "value")
SHW = "🚿️shw-system"
EQUIPMENT = "⛽️plant-equipment"
PUMPS = "💦️loop-pump"
CONNECTIONS = "🪢️plant-connection"
AIR = "🪭️air-system-design"


def equipment_id(role="target"):
    return integer("Plant equipment", "Erzeuger", role, "plantComponent" if role == "target" else None)


# (ledger, group, emoji, folder, slug, category, collection, entity, verb, past, English label, German label, properties)
LEAVES = [
    (544, "🔧️zone-equipment", "🎛️", "replace-design", "replace-zone-equipment-design", "replace-row", "zone_equipment", "zone-equipment", "replace", "Replaced", "Replace zone equipment design", "Auslegung des Zonengeräts ersetzen", ZONE_DESIGN),
    (627, EQUIPMENT, "✨️", "create", "create-plant-equipment", "create-row", "plant_equipment", "plant-equipment", "create", "Created", "Create plant equipment", "Erzeuger erstellen", {"index": INDEX, "id": equipment_id("identity"), "name": string("Name", "Name"), **PLANT_DESIGN}),
    (628, EQUIPMENT, "🗑️", "delete", "delete-plant-equipment", "delete-row", "plant_equipment", "plant-equipment", "delete", "Deleted", "Delete plant equipment", "Erzeuger löschen", {"id": equipment_id()}),
    (629, EQUIPMENT, "🏷️", "rename", "rename-plant-equipment", "name-row", "plant_equipment", "plant-equipment", "rename", "Renamed", "Rename plant equipment", "Erzeuger umbenennen", {"id": equipment_id(), "newName": string("Name", "Name")}),
    (630, EQUIPMENT, "🔁️", "replace-design", "replace-plant-equipment-design", "replace-row", "plant_equipment", "plant-equipment", "replace", "Replaced", "Replace plant equipment design", "Erzeugerauslegung ersetzen", {"id": equipment_id(), **PLANT_DESIGN}),
    (631, PUMPS, "📌️", "set", "set-loop-pump", "set-row", "loop_pumps", "loop-pump", "set", "Set", "Set loop pump", "Kreispumpe festlegen", PUMP),
    (632, PUMPS, "🧹️", "clear", "clear-loop-pump", "clear-row", "loop_pumps", "loop-pump", "clear", "Cleared", "Clear loop pump", "Kreispumpe entfernen", only(PUMP, "loopId")),
    (633, CONNECTIONS, "📌️", "set", "set-plant-connection", "set-row", "plant_connections", "plant-connection", "set", "Set", "Connect coils to loops", "Register an Kreise anschließen", CONNECTION),
    (634, CONNECTIONS, "🧹️", "clear", "clear-plant-connection", "clear-row", "plant_connections", "plant-connection", "clear", "Cleared", "Disconnect coils from loops", "Register von Kreisen trennen", only(CONNECTION, "equipmentId")),
    (635, AIR, "✨️", "create", "create-air-system-design", "create-row", "air_system_designs", "air-system-design", "create", "Created", "Create air system design", "Luftanlagenauslegung erstellen", {"index": INDEX, "id": integer("Air system design", "Luftanlagenauslegung", "identity"), **AIR_DESIGN}),
    (636, AIR, "🗑️", "delete", "delete-air-system-design", "delete-row", "air_system_designs", "air-system-design", "delete", "Deleted", "Delete air system design", "Luftanlagenauslegung löschen", {"id": integer("Air system design", "Luftanlagenauslegung", "target", "airSystemDesign")}),
    (637, AIR, "🔁️", "replace", "replace-air-system-design", "replace-row", "air_system_designs", "air-system-design", "replace", "Replaced", "Replace air system design", "Luftanlagenauslegung ersetzen", {"id": integer("Air system design", "Luftanlagenauslegung", "target", "airSystemDesign"), **AIR_DESIGN}),
    (752, SHW, "🧣️", "change-loss-coefficient", "change-shw-system-loss-coefficient", "scalar-row", "shw_systems", "service-hot-water-system", "change", "Changed", "Change tank heat loss coefficient", "Wärmeverlustkoeffizienten des Speichers ändern", shw_scalar("newUaWPerK", number("Tank heat loss coefficient UA", "Wärmeverlustkoeffizient UA", "W/K", **NONNEGATIVE), "ua")),
    (753, SHW, "🚰️", "change-mains-temperature", "change-shw-system-mains-temperature", "guarded-scalar-row", "shw_systems", "service-hot-water-system", "change", "Changed", "Change mains water temperature", "Kaltwassertemperatur ändern", shw_scalar("newMainsTemperatureC", number("Mains water temperature", "Kaltwassertemperatur", "°C", minimum=0, maximum=100), "mains")),
    (754, SHW, "🌡️", "change-ambient-temperature", "change-shw-system-ambient-temperature", "scalar-row", "shw_systems", "service-hot-water-system", "change", "Changed", "Change temperature around the tank", "Umgebungstemperatur des Speichers ändern", shw_scalar("newAmbientTemperatureC", number("Temperature around the tank", "Umgebungstemperatur des Speichers", "°C"), "ambient")),
    (755, SHW, "🚿️", "change-peak-draw", "change-shw-system-peak-draw", "scalar-row", "shw_systems", "service-hot-water-system", "change", "Changed", "Change peak hot water draw", "Maximale Warmwasserzapfung ändern", shw_scalar("newPeakDrawLS", number("Peak hot water draw", "Maximale Warmwasserzapfung", "l/s", **NONNEGATIVE), "peak")),
    (756, SHW, "♨️", "replace-heater", "replace-shw-system-heater", "replace-row", "shw_systems", "service-hot-water-system", "replace", "Replaced", "Replace water heater", "Warmwasserbereiter ersetzen", {"id": integer("Hot water system", "Warmwassersystem", "target", "serviceHotWaterSystem"), "source": choice("Heat source", "Wärmeerzeugung", SOURCES), "efficiency": number("Efficiency or COP", "Wirkungsgrad oder Leistungszahl", **POSITIVE)}),
]

ROWS = {"zone_equipment": ("StateZoneEquipmentAssignment", "controls"), "shw_systems": ("StateShwSystemConfig", "generation"), "plant_equipment": ("StatePlantEquipment", "systems"),
        "loop_pumps": ("StateLoopPump", "systems"), "plant_connections": ("StatePlantConnection", "systems"), "air_system_designs": ("StateAirSystemDesign", "systems")}


def camel(slug):
    return "".join(part.capitalize() for part in slug.split("-"))


def snake(name):
    return "".join("_" + c.lower() if c.isupper() else c for c in name)


def write(path, content):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")


def payload_schema(slug, category, collection, entity, verb, past, en, de, properties):
    variant = camel(slug)
    tag = variant[0].lower() + variant[1:]
    row, branch = ROWS[collection]
    out = {
        "$schema": "http://json-schema.org/draft-07/schema#",
        "$id": f"https://json.schemas.assets.semio-tech.com/s/energy/model/mutation/{slug}/schema.json",
        "title": variant,
        "type": "object",
        "additionalProperties": False,
        "required": ["mutation", *properties],
        "properties": {"mutation": {"const": tag}},
    }
    for order, (key, spec) in enumerate(properties.items(), 1):
        out["properties"][key] = {**spec, "x-semio-ui": {**spec["x-semio-ui"], "order": order * 10}}
    operation = {"category": category.removeprefix("guarded-"), "row": row, "branchType": f"Model{branch.removesuffix('s').capitalize()}State", "branch": branch, "collection": collection}
    keys = list(properties)
    if category.endswith("scalar-row"):
        operation.update(field=snake(keys[1].removeprefix("new").replace(keys[1][3], keys[1][3].lower(), 1)), input=snake(keys[1]), key="id")
    operation.update(
        labels=text(en, de),
        semantics={"verb": verb, "entity": entity, "kind": slug, "record": past + camel(slug.split("-", 1)[1])},
        diagnostics={
            "invalid": {"level": "fatal", "code": "mutation.invariant", "message": "The authored values violate their declared bounds."},
            "missing": {"level": "error", "code": "mutation.target-missing", "message": "The addressed object does not exist."},
            "unchanged": {"level": "warning", "code": "mutation.no-op", "message": "The model already carries these values."},
        },
    )
    out["x-semio-energy-operation"] = operation
    return out


def descriptor(group, folder_name, emoji, slug, tag):
    variant = camel(slug)
    return {"schemaVersion": 1, "owner": f"{MUTATIONS}/{group}/{folder_name}", "semanticKind": slug, "displayName": " ".join(part.capitalize() for part in slug.split("-")), "emoji": emoji,
            "aggregateVariant": variant, "payloadSchema": "🧬️schema/🔣️.json", "textOpcode": slug, "binaryTag": tag, "invertibility": "explicit-mutation", "diffParticipation": "detect",
            "outcomeClasses": ["applied", "no-op", "rejected"], "composition": "atomic", "requiredLanguageSurfaces": ["rust", "json-schema", "text", "binary"]}


SCALARS = {
    "change-shw-system-loss-coefficient": ("ua_w_per_k", "!(value.is_finite() && value >= 0.0)", "tank heat loss coefficient (W/K) must be a non-negative finite value", 2.0, -1.0),
    "change-shw-system-ambient-temperature": ("ambient_temperature_c", "!value.is_finite()", "temperature around the tank (°C) must be finite", 15.0, None),
    "change-shw-system-peak-draw": ("peak_draw_l_s", "!(value.is_finite() && value >= 0.0)", "peak hot water draw (l/s) must be a non-negative finite value", 0.25, -0.1),
}


def rust_leaf(leaf_dir, emoji, folder_name, slug, past, en, de, key):
    field, invalid, rule, applies, refuses = SCALARS[slug]
    variant, module = camel(slug), slug.replace("-", "_")
    new = f"new_{field}"
    write(leaf_dir / "🦀️.rs", f'''//! {emoji} Energy model mutation — `{variant}`: {en} of one service hot water system, addressed by id.

use semio_framework_value_derive::{{FromValue as FromValueDerive, ToValue as ToValueDerive}};

//#region 🔖️Mutation
/// {emoji} `{slug}` payload. {en} of one service hot water system, addressed by id.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::NativeReceive, semio_s_artifact_energy_model_native_derive::EnergyNativeMutation, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[energy_native(schema="🧬️schema/🔣️.json")]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "{slug}")]
pub struct {variant} {{
    pub id: crate::model::EntityId,
    pub {new}: f64,
}}

/// 🏗️ Builder — wraps the payload in whichever dispatch aggregate the caller names.
pub fn {module}<Op: From<{variant}>>(id: crate::model::EntityId, {new}: f64) -> Op {{
    {variant} {{ id, {new} }}.into()
}}
//#endregion 🔖️Mutation
''')
    write(leaf_dir / "🔺️diff/🦀️.rs", f'''//! 🔺️ Sparse diff builder for `{variant}` — built straight from the payload and BASE.

use crate::diff::{{ModelPatch, ReferenceEnergyModelDiff as EnergyModelDiff, ShwSystemConfigPatch}};
use crate::diff_patch::Rows;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Diff
/// 🚫️ Whether the authored value is outside its bounds.
pub fn inadmissible(value: f64) -> bool {{
    {invalid}
}}

pub fn diff(payload: &super::{variant}, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {{
    let Some(existing) = base.model.shw_systems.iter().find(|item| item.id == payload.id) else {{
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Service hot water system {{}} does not exist.", payload.id.0), [payload.id.0.to_string()]);
    }};
    if inadmissible(payload.{new}) {{
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Service hot water system {{}}: {rule}, got {{}}.", payload.id.0, payload.{new}), [payload.id.0.to_string()]);
    }}
    if existing.{field} == payload.{new} {{
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Service hot water system {{}} already carries this value: {{}}.", payload.id.0, payload.{new}));
    }}
    protocol::MutationOutcome::new(EnergyModelDiff::of(ModelPatch {{ shw_systems: Rows::modifying(ShwSystemConfigPatch {{ {field}: Some(payload.{new}), ..ShwSystemConfigPatch::of(payload.id) }}), ..Default::default() }}))
}}
//#endregion 🔖️Diff
''')
    write(leaf_dir / "↩️inverse/🦀️.rs", f'''//! ↩️ Inverse for `{variant}` — always computed from BASE, never by inverting the delta.

use crate as vocabulary;
use crate::snapshot::reference::EnergyModelSnapshot;

//#region 🔖️Inverse
/// ↩️ A refused or no-op forward step has nothing to undo, so it answers with no steps at all.
pub fn inverse<Op>(payload: &super::{variant}, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<super::{variant}>,
{{
    Ok(match base.model.shw_systems.iter().find(|item| item.id == payload.id) {{
        Some(item) if item.{field} != payload.{new} && !super::diff::inadmissible(payload.{new}) => vec![vocabulary::{module}(payload.id, item.{field})],
        _ => Vec::new(),
    }})
}}
//#endregion 🔖️Inverse
''')
    write(leaf_dir / "🧊️reference/🦀️.rs", f'''//! 🧊️ Whole-value reference semantics are separate from the authored retained payload and native producer.
use super::{variant};
use crate::{{diff::ReferenceEnergyModelDiff as EnergyModelDiff, snapshot::reference::EnergyModelSnapshot}};
impl<Op> protocol::MutationKind<EnergyModelSnapshot, Op> for {variant}
where
    Op: protocol::Mutation<EnergyModelSnapshot, Diff = EnergyModelDiff> + From<{variant}>,
{{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {{ verb: "change", entity: "service-hot-water-system", kind: "{slug}", record: "{past}{camel(slug.split('-', 1)[1])}" }};

    fn label(&self) -> semio_ui_locale::LocalizedLabel {{
        semio_ui_locale::LocalizedLabel::native(&format!("{en} of system {{}}", self.id.0), &format!("{de} (System {{}})", self.id.0))
    }}

    fn target(&self) -> Vec<String> {{
        vec![self.id.0.to_string()]
    }}
}}

impl<Op> protocol::ColdMutationKind<EnergyModelSnapshot, Op> for {variant}
where
    Op: protocol::ColdMutation<EnergyModelSnapshot, ReferenceDiff = EnergyModelDiff> + From<{variant}>,
{{
    fn diff(&self, base: &EnergyModelSnapshot) -> protocol::MutationOutcome<EnergyModelDiff> {{
        super::diff::diff(self, base)
    }}

    fn inverse(&self, base: &EnergyModelSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {{
        super::inverse::inverse(self, base)
    }}
}}
''')
    cases = [("✅️applies", applies, "changes the value")] + ([("⛔️refuses", refuses, "refuses a value outside its bounds")] if refuses is not None else [("⛔️refuses", applies, "refuses an unknown system")])
    for case, value, what in cases:
        target = 999 if refuses is None and case.startswith("⛔️") else 400
        laws = ["writes_the_committed_vector_when_requested:write_when_requested", "forward_reaches_the_committed_after_snapshot:assert_forward", "inverse_restores_the_committed_before_snapshot:assert_inverse",
                "committed_documents_are_canonical:assert_canonical", "declared_outcome_holds:assert_outcome", "produces_the_committed_diff:assert_diff",
                "committed_diff_is_canonical:assert_diff_canonical", "committed_diff_alone_carries_before_to_after:assert_diff_applies"]
        tests = "".join(f"\n#[semio_framework_async_macros::async_test]\nasync fn {name}() {{\n    fixtures::{call}(&case());\n}}\n" for name, call in (law.split(":") for law in laws))
        tests += "".join(f"\n#[semio_framework_async_macros::async_test]\nasync fn {name}() {{\n    fixtures::{call}(&case()).await;\n}}\n" for name, call in [("semantic_descriptor_and_inverse_are_complete", "assert_semantics"), ("inverse_and_absorb_laws_hold", "assert_laws")])
        write(leaf_dir / f"🧪️tests/{case}/🦀️.rs", f'''//! 🧪️ `{slug}` fixture — `{case}`: {what}.

use crate::fixtures::{{self, snapshot, zone, Case}};
use crate::mutations::EnergyModelMutation;
use crate::snapshot::reference::EnergyModelSnapshot;

fn scenario() -> (EnergyModelSnapshot, EnergyModelMutation) {{
    let mut model = crate::model::Model {{ name: "BESTEST 600".into(), ..crate::model::Model::default() }};
    model.zones.push(zone(1, "ZONE ONE"));
    model.schedules.constants.push(crate::schedule::ConstantSchedule {{ id: crate::schedule::ScheduleId(1), value: 1.0 }});
    model.shw_systems.push(crate::model::ShwSystemConfig {{ id: crate::model::EntityId(400), heater_capacity_w: 4500.0, storage_volume_m3: 0.3, setpoint_c: 55.0, schedule_id: crate::schedule::ScheduleId(1), ua_w_per_k: 1.5, source: crate::model::HeatSourceKind::Electricity, efficiency: 1.0, mains_temperature_c: 10.0, ambient_temperature_c: 20.0, peak_draw_l_s: 0.1 }});
    (snapshot(model), super::{module}(crate::model::EntityId({target}), {value!r}))
}}

fn case() -> Case {{
    Case::load("{slug}", "{SHW}/{folder_name}/{case}", scenario)
}}
{tests}''')


manifest = []
for ordinal, (ledger, group, emoji, stem, slug, category, collection, entity, verb, past, en, de, properties) in enumerate(LEAVES):
    folder_name = f"{emoji}{stem}"
    leaf_dir = pathlib.Path(MUTATIONS) / group / folder_name
    schema = payload_schema(slug, category, collection, entity, verb, past, en, de, properties)
    write(leaf_dir / "🧬️schema/🔣️.json", json.dumps(schema, indent=2, ensure_ascii=False) + "\n")
    write(leaf_dir / "🔣️.json", json.dumps(descriptor(group, folder_name, emoji, slug, FIRST_TAG + ordinal), indent=2, ensure_ascii=False) + "\n")
    if slug in SCALARS:
        rust_leaf(leaf_dir, emoji, folder_name, slug, past, en, de, "id")
    manifest.append((ledger, FIRST_TAG + ordinal, FIRST_PROTO + ordinal, slug, f"{group}/{folder_name}", "rust" if slug in SCALARS else "schema"))

for row in manifest:
    print("| " + " | ".join(map(str, row)) + " |")
