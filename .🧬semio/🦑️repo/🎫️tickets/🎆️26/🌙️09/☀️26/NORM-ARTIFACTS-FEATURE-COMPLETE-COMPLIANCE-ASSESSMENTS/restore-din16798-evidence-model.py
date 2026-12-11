from pathlib import Path
import json

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any")
schema = root / "🧬️schema"
snapshot = schema / "📸️snapshot"
diff = schema / "🔺️diff"
mutations = schema / "🧬️mutations"

monthly_fields = {"scope": "String", "reference": "String", "year": "u32",
                  **{f"m{m:02}_hours": "Option<f64>" for m in range(1, 13)},
                  "supply_power_kw": "Option<f64>", "extract_power_kw": "Option<f64>", "control_factor": "Option<f64>"}
inspection_fields = {"supply_airflow_m3_h": "Option<f64>", "supply_airflow_reference": "String",
                     "extract_airflow_m3_h": "Option<f64>", "extract_airflow_reference": "String",
                     "building_use_periods": "String", "control_operating_periods": "String",
                     "operating_period_comparison": "String", "fan_power_kw": "Option<f64>",
                     "fan_power_reference": "Option<String>", "filter_findings": "Option<String>"}


def camel(name):
    words = name.split("_")
    return words[0] + "".join(word[:1].upper() + word[1:] for word in words[1:])


def attribute(typ):
    if typ == "String":
        return {"type": "string"}
    if typ == "u32":
        return {"type": "integer", "minimum": 0, "maximum": 4294967295}
    return {"type": ["string" if typ == "Option<String>" else "number", "null"]}


def replace(path, old, new):
    text = path.read_text(encoding="utf-8")
    if new in text:
        return
    assert text.count(old) == 1, (path, old)
    path.write_text(text.replace(old, new), encoding="utf-8")


def json_edit(path, edit):
    data = json.loads(path.read_text(encoding="utf-8"))
    edit(data)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def snapshot_types(data):
    definitions = data["$defs"]
    fields = {camel(key): attribute(typ) for key, typ in monthly_fields.items()}
    definitions["MonthlyFanEvidence"] = {"type": "object", "required": list(fields), "properties": fields, "additionalProperties": False}
    definitions["VentSystemDocument"]["properties"]["monthlyFanEvidence"] = {"anyOf": [{"$ref": "#/$defs/MonthlyFanEvidence"}, {"type": "null"}]}
    record = definitions["VentilationInspectionEvidence"]
    for field, typ in inspection_fields.items():
        record["properties"][camel(field)] = attribute(typ)


def diff_types(data):
    props = data["$defs"]["Din16798VentSystemPatch"]["properties"]
    props["monthlyFanEvidence"] = {"anyOf": [{"$ref": "https://json.schemas.assets.semio-tech.com/s/norm/din16798/snapshot.json#/$defs/MonthlyFanEvidence"}, {"type": "null"}]}
    props["clearMonthlyFanEvidence"] = {"type": ["boolean", "null"]}


def mutation_types(data):
    for kind in ("change", "clear"):
        variant = f"{kind.capitalize()}VentMonthlyFanEvidence"
        leaf = f"https://json.schemas.assets.semio-tech.com/s/norm/din16798/mutation/{kind}-vent-monthly-fan-evidence/schema.json"
        if not any(variant in branch.get("properties", {}) for branch in data["oneOf"]):
            index = next(i for i, branch in enumerate(data["oneOf"]) if "ChangeVentInspectionEvidence" in branch.get("properties", {}))
            data["oneOf"].insert(index, {"type": "object", "required": [variant], "properties": {variant: {"$ref": leaf}}, "additionalProperties": False})


json_edit(snapshot / "🔣️.json", snapshot_types)
json_edit(diff / "🔣️.json", diff_types)
json_edit(mutations / "🔣️.json", mutation_types)

rust = snapshot / "🦀️.rs"
text = rust.read_text(encoding="utf-8")
if "pub struct MonthlyFanEvidence" not in text:
    found = text.index("pub struct VentSystemDocument")
    boundary = text.rfind("#[derive(", 0, found)
    attrs = text[boundary:found]
    fields = "".join(f"    pub {field}: {typ},\n" for field, typ in monthly_fields.items())
    hours = ", ".join(f"self.m{m:02}_hours" for m in range(1, 13))
    record = f"""/// 📅️ Documented inputs for annual and monthly installed fan electricity under the Slovenian simplified method.
{attrs}pub struct MonthlyFanEvidence {{
{fields}}}

impl MonthlyFanEvidence {{
    pub fn monthly_hours(&self) -> [Option<f64>; 12] {{
        [{hours}]
    }}
}}

"""
    text = text[:boundary] + record + text[boundary:]
    text = text.replace("    pub inspection_evidence: Option<VentilationInspectionEvidence>,", """    pub inspection_evidence: Option<VentilationInspectionEvidence>,
    #[cfg_attr(any(test, feature = "test-support"), serde(skip_serializing_if = "Option::is_none"))]
    pub monthly_fan_evidence: Option<MonthlyFanEvidence>,""", 1)
    text = text.replace("            inspection_evidence: None,", "            inspection_evidence: None,\n            monthly_fan_evidence: None,", 1)
    extra = "".join('    #[cfg_attr(any(test, feature = "test-support"), serde(default))]\n    #[value(default)]\n' + f"    pub {field}: {typ},\n" for field, typ in inspection_fields.items())
    text = text.replace("    pub recommendations: String,\n}", "    pub recommendations: String,\n" + extra + "}", 1)
    text = text.replace("PartialEq, semio_framework_dsl_record_derive::DslRecord", "PartialEq, semio_framework_dsl_record_derive::DslRecord", 1)
    a = text.index("pub struct VentilationInspectionEvidence")
    b = text.rfind("#[derive(", 0, a)
    text = text[:b] + text[b:a].replace("#[derive(Clone, Debug, PartialEq,", "#[derive(Clone, Debug, Default, PartialEq,", 1) + text[a:]
    rust.write_text(text, encoding="utf-8")

replace(diff / "🦀️.rs", "VentilationInspectionEvidence => clear_inspection_evidence }", "VentilationInspectionEvidence => clear_inspection_evidence, monthly_fan_evidence: semio_s_artifact_norm_din16798_model::MonthlyFanEvidence => clear_monthly_fan_evidence }")

for path in [mutations / "🗺️zones-more/🦀️.rs"]:
    replace(path, "#[path = \"../🗂️change-vent-inspection-evidence/🦀️.rs\"]", "#[path = \"../📅️change-vent-monthly-fan-evidence/🦀️.rs\"]\npub mod change_vent_monthly_fan_evidence;\n#[path = \"../🧹️clear-vent-monthly-fan-evidence/🦀️.rs\"]\npub mod clear_vent_monthly_fan_evidence;\n\n#[path = \"../🗂️change-vent-inspection-evidence/🦀️.rs\"]")
replace(mutations / "🗺️zones/🦀️.rs", "zones_more::{change_vent_inspection_evidence,", "zones_more::{change_vent_monthly_fan_evidence, clear_vent_monthly_fan_evidence, change_vent_inspection_evidence,")
aggregate = mutations / "🦀️.rs"
replace(aggregate, "mut_zones::{change_vent_inspection_evidence, clear_vent_inspection_evidence};", "mut_zones::{change_vent_monthly_fan_evidence, clear_vent_monthly_fan_evidence, change_vent_inspection_evidence, clear_vent_inspection_evidence};")
replace(aggregate, "    ChangeVentInspectionEvidence(change_vent_inspection_evidence::ChangeVentInspectionEvidence),", "    ChangeVentMonthlyFanEvidence(change_vent_monthly_fan_evidence::ChangeVentMonthlyFanEvidence),\n    ClearVentMonthlyFanEvidence(clear_vent_monthly_fan_evidence::ClearVentMonthlyFanEvidence),\n    ChangeVentInspectionEvidence(change_vent_inspection_evidence::ChangeVentInspectionEvidence),")
replace(aggregate, '    "change-vent-inspection-evidence",', '    "change-vent-monthly-fan-evidence",\n    "clear-vent-monthly-fan-evidence",\n    "change-vent-inspection-evidence",')
