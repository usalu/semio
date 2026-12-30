"""❄️ Adds the recorded mechanical cooling of a zone to DIN EN 16798: schema, twins, one mutation, IO, the choice between adaptive and fixed limits, tests and fixtures.

usage: python3 -I din16798-mechanical-cooling.py [--check | --go] <repository root>
Needs the local air temperature step and the registry reads. Every replacement is prepared in memory first; one missing anchor writes nothing. A tree that already has the field is refused.
"""
import json, re, sys
from pathlib import Path

if len(sys.argv) != 3 or sys.argv[1] not in ("--check", "--go"):
    sys.exit(__doc__)
ROOT = Path(sys.argv[2]).resolve()
NORM = ROOT / "✏️s/🔌️plugins/📕️norm"
ANY = NORM / "🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any"
MUT, FIX = ANY / "🧬️schema/🧬️mutations", ANY / "🧪️tests/🧫️fixtures"
CHECKS = ANY / "🧬️schema/💡️inferences/⚖️checks"
INDEX = ROOT / "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/📕️norm.json"
FIRST = (ANY / "🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf-8")
if "mechanicalCooling" in FIRST:
    sys.exit("refused: the field is already there")
if "localAirTemperatureC" not in FIRST:
    sys.exit("refused: the local air temperature step comes first")
STAGED = {}
WIRE = ["unknown", "present", "absent"]
MODEL = "semio_s_artifact_norm_din16798_model::MechanicalCooling"


def load(path):
    return STAGED[path] if path in STAGED else path.read_text(encoding="utf-8")


def edit(path, *steps):
    text = load(path)
    for step in steps:
        try:
            text = step(text)
        except (AssertionError, ValueError, StopIteration) as error:
            sys.exit(f"nothing written, {path.relative_to(ROOT)}: {error!r}")
    STAGED[path] = text


def swap(old, new, count=1):
    def step(text):
        assert text.count(old) == count, (text.count(old), old[:160])
        return text.replace(old, new)
    return step


def after(anchor, addition, count=1):
    return swap(anchor, anchor + addition, count)


NAMES = [
    ("ComfortModel", "MechanicalCooling"), ("comfort-model", "mechanical-cooling"), ("comfort_model", "mechanical_cooling"),
    ("COMFORT_MODEL", "MECHANICAL_COOLING"), ("comfortModel", "mechanicalCooling"), ("Comfort Model", "Mechanical Cooling"), ("🧭️", "🆒️"),
]


def renamed(text):
    for old, new in NAMES:
        text = text.replace(old, new)
    return text


def lines(count=1, change=lambda text: text):
    """Copies every single line that names the comfort model mutation behind itself, renamed."""
    def step(text):
        out, found = [], 0
        for line in text.split("\n"):
            out.append(line)
            if re.search(r"change[-_]zone[-_]comfort[-_]model|ChangeZoneComfortModel", line, re.I) and not line.rstrip().endswith("{"):
                out.append(change(renamed(line)))
                found += 1
        assert found == count, (found, count)
        return "\n".join(out)
    return step


def arm(head):
    """Copies one match arm of the comfort model behind itself, renamed."""
    def step(text):
        assert text.count(head) == 1, (text.count(head), head)
        start = text.index(head)
        end = text.index("\n            }\n", start) + len("\n            }\n")
        return text[:end] + renamed(text[start:end]) + text[end:]
    return step


def structured(change):
    def step(text):
        data = json.loads(text)
        change(data)
        return json.dumps(data, ensure_ascii=False, indent=2) + ("\n" if text.endswith("\n") else "")
    return step


# region 🧬️Schema
SNAP, DIFF = ANY / "🧬️schema/📸️snapshot", ANY / "🧬️schema/🔺️diff"
LABEL = {"en": "Mechanical cooling of the room", "de": "Maschinelle Kühlung des Raums"}
TEXT = {
    "en": "Whether the room has mechanical cooling. With the adaptive model it decides which limits apply; while it is not recorded, those verdicts stay open.",
    "de": "Ob der Raum maschinell gekühlt wird. Beim adaptiven Modell entscheidet die Angabe, welche Grenzwerte gelten; solange sie fehlt, bleiben diese Nachweise offen.",
}
OPTIONS = {"unknown": ("Not recorded", "Nicht erfasst"), "present": ("Mechanically cooled", "Maschinell gekühlt"), "absent": ("No mechanical cooling", "Keine maschinelle Kühlung")}


def block(data, indent):
    return json.dumps(data, ensure_ascii=False, indent=2).replace("\n", "\n" + " " * indent)


DEFINITION = {"title": "MechanicalCooling", "type": "string", "enum": WIRE, "x-semio-ui": {"options": {wire: {"en": en, "de": de} for wire, (en, de) in OPTIONS.items()}}, "x-semio-formats": ["🔣️jsonschema"]}
FIELD = {"$ref": "#/$defs/MechanicalCooling", "x-semio-ui": {"widget": "select", "label": LABEL, "description": TEXT}}
REMOTE = "https://json.schemas.assets.semio-tech.com/s/norm/din16798/snapshot.json#/$defs/MechanicalCooling"


def snapshot_schema(text):
    at = text.index('    "ZoneDocument": {')
    head, zone = text[:at], text[at:]
    zone = swap('        "ventSystemId"\n      ],', '        "ventSystemId",\n        "mechanicalCooling"\n      ],')(zone)
    start = zone.index('        "localAirTemperatureC": {')
    end = zone.index("\n        }\n", start) + len("\n        }")
    zone = zone[:end] + ',\n        "mechanicalCooling": ' + block(FIELD, 8) + zone[end:]
    text = head + zone
    start = text.index('    "AnnexChoice": {')
    return text[:start] + '    "MechanicalCooling": ' + block(DEFINITION, 4) + ",\n" + text[start:]


def diff_schema(text):
    start = text.index('        "ventSystemId": {', text.index('"Din16798ZonePatch": {'))
    end = text.index("\n        }", start) + len("\n        }")
    return text[:end] + ',\n        "mechanicalCooling": ' + block({"anyOf": [{"$ref": REMOTE}, {"type": "null"}]}, 8) + text[end:]


ENUM = '''/// ❄️ Whether a room has mechanical cooling, which decides between the adaptive and the fixed comfort limits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum MechanicalCooling {
    #[default]
    Unknown,
    Present,
    Absent,
}

impl MechanicalCooling {
    /// 🏷️ Every wire spelling, in declaration order.
    pub const NAMES: &'static [&'static str] = &["unknown", "present", "absent"];

    /// 🏷️ The wire spelling of this state.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Present => "present",
            Self::Absent => "absent",
        }
    }

    /// 🔎️ The state with this wire spelling.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "unknown" => Some(Self::Unknown),
            "present" => Some(Self::Present),
            "absent" => Some(Self::Absent),
            _ => None,
        }
    }
}

'''
edit(SNAP / "🔣️.json", snapshot_schema)
edit(SNAP / "🦀️.rs",
     swap("/// 🚪 Assessed room/zone for DIN EN 16798-1 indoor environment.\n", ENUM + "/// 🚪 Assessed room/zone for DIN EN 16798-1 indoor environment.\n"),
     after("    pub local_air_temperature_c: Option<f64>,\n", "    /// ❄️ Mechanical cooling of the room; `Unknown` leaves the verdicts of the adaptive model open.\n    pub mechanical_cooling: MechanicalCooling,\n"),
     after("            local_air_temperature_c: None,\n", "            mechanical_cooling: MechanicalCooling::Unknown,\n"))
edit(SNAP / "🔗️.graphql", after("  localAirTemperatureC: Float\n", "  mechanicalCooling: String!\n"))
edit(SNAP / "🛰️.proto", after("  optional double local_air_temperature_c = 27;\n", "  string mechanical_cooling = 28;\n"))
READ = "localAirTemperatureC: normWireDefault(normWireNullable(normWireNumber), () => null)"
edit(SNAP / "🟦️.ts",
     after("  localAirTemperatureC: number | null;\n", "  mechanicalCooling: Din16798MechanicalCooling;\n"),
     after(READ, ", mechanicalCooling: normWireRequired(normWireRef(() => parseDin16798MechanicalCooling))"),
     after('export type Din16798AnnexChoice = "En" | "De";\n', '\nexport type Din16798MechanicalCooling = "unknown" | "present" | "absent";\n'),
     after('export const parseDin16798AnnexChoice: NormWireReader<Din16798AnnexChoice> = normWireLiteral("En", "De");\n', 'export const parseDin16798MechanicalCooling: NormWireReader<Din16798MechanicalCooling> = normWireLiteral("unknown", "present", "absent");\n'))
edit(DIFF / "🔣️.json", diff_schema)
edit(DIFF / "🔗️.graphql", swap("  ventSystemId: String\n", "  ventSystemId: String\n  mechanicalCooling: String\n"))
edit(DIFF / "🛰️.proto", after("  optional string vent_system_id = 20;\n", "  optional string mechanical_cooling = 33;\n"))
edit(DIFF / "🟦️.ts",
     after("  ventSystemId: string | null;\n", "  mechanicalCooling: Din16798MechanicalCooling | null;\n"),
     after("ventSystemId: normWireDefault(normWireNullable(normWireString), () => null)", ", mechanicalCooling: normWireDefault(normWireNullable(parseDin16798MechanicalCooling), () => null)"),
     swap("type Din16798ZoneDocument, parseDin16798LocalThermalComfortEvidence", "type Din16798ZoneDocument, type Din16798MechanicalCooling, parseDin16798MechanicalCooling, parseDin16798LocalThermalComfortEvidence"))
edit(DIFF / "🦀️.rs", after("vent_method: String, vent_system_id: String", f", mechanical_cooling: {MODEL}"))
# endregion 🧬️Schema

# region 🧬️Mutation
LEAF = "🧭️change-zone-comfort-model"
for file in sorted((MUT / LEAF).rglob("*")):
    if file.is_file():
        STAGED[MUT / renamed(LEAF) / file.relative_to(MUT / LEAF)] = renamed(load(file))
NEW = MUT / renamed(LEAF)
edit(NEW / "🔣️.json", swap('"binaryTag": 15', '"binaryTag": 69'))
edit(NEW / "🦀️.rs", swap("    pub new_mechanical_cooling: String,", f"    pub new_mechanical_cooling: {MODEL},"),
     swap('native("Change thermal comfort model of the zone", "Behaglichkeitsmodell der Zone ändern")', 'native("Change mechanical cooling of the zone", "Maschinelle Kühlung der Zone ändern")'))
edit(NEW / "🔺️diff/🦀️.rs", swap("Some(payload.new_mechanical_cooling.clone())", "Some(payload.new_mechanical_cooling)"))
edit(NEW / "↩️inverse/🦀️.rs", swap("new_mechanical_cooling: z.mechanical_cooling.clone()", "new_mechanical_cooling: z.mechanical_cooling"))
edit(NEW / "🧬️schema/🔣️.json", structured(lambda data: data["properties"].update(newMechanicalCooling={"$ref": REMOTE, "x-semio-ui": {"widget": "select", "role": "value", "label": LABEL, "description": TEXT, "group": "comfort", "order": 21}})))
edit(NEW / "🧬️schema/🟦️.ts",
     swap("newMechanicalCooling: string;", "newMechanicalCooling: Din16798MechanicalCooling;"),
     swap("newMechanicalCooling: normWireRequired(normWireString)", "newMechanicalCooling: normWireRequired(parseDin16798MechanicalCooling)"),
     after('from "@semio-tech/norm-js/registry/contract";\n', 'import { type Din16798MechanicalCooling, parseDin16798MechanicalCooling } from "../../../📸️snapshot/🟦️.ts";\n'))


def aggregate(text):
    end = text.rindex("\n    }\n  ]")+ len("\n    }")
    start = text.rindex("    {\n", 0, text.index('"ChangeZoneComfortModel"'))
    stop = text.index("\n    }", start) + len("\n    }")
    return text[:end] + ",\n" + renamed(text[start:stop]) + text[end:]


edit(MUT / "🔣️.json", aggregate)
edit(MUT / "🔗️.graphql", after(" clear_zone_local_air_temperature_c", " change_zone_mechanical_cooling"))


def tail(marker, count):
    """Copies the comfort model line holding `marker` behind the last local air temperature line of the same kind."""
    def step(text):
        rows = text.split("\n")
        own = [row for row in rows if "ComfortModel" in row or "comfort_model" in row or "comfort-model" in row]
        own = [row for row in own if marker in row]
        assert len(own) == count, (len(own), count, marker)
        for row in own:
            twin = row.replace("ComfortModel", "LocalAirTemperatureC").replace("comfort_model", "local_air_temperature_c").replace("comfort-model", "local-air-temperature-c").replace("Change", "Clear").replace("change", "clear")
            twin = twin.replace("🧭️clear-zone", "🌡️clear-zone").replace("mut_thermal", "mut_zones")
            at = [index for index, line in enumerate(rows) if line.rstrip(";") == twin.rstrip(";")]
            assert len(at) == 1, (len(at), twin)
            closes = rows[at[0]].endswith(";") and not row.endswith(";")
            rows[at[0]] = rows[at[0]].rstrip(";") if closes else rows[at[0]]
            rows.insert(at[0] + 1, renamed(row) + (";" if closes else ""))
        return "\n".join(rows)
    return step


edit(MUT / "🟦️.ts", tail("import", 1), tail(": parse", 1), tail("  | {", 1))
edit(MUT / "🦀️.rs", after("use semio_s_artifact_norm_din16798_mut_thermal::change_zone_comfort_model;\n", "use semio_s_artifact_norm_din16798_mut_thermal::change_zone_mechanical_cooling;\n"),
     tail("    ChangeZoneComfortModel(", 1), tail('    "change-zone-comfort-model",', 1))
edit(MUT / "🌡️thermal/🦀️.rs", after('#[path = "../🧭️change-zone-comfort-model/🦀️.rs"]\npub mod change_zone_comfort_model;\n', '#[path = "../🆒️change-zone-mechanical-cooling/🦀️.rs"]\npub mod change_zone_mechanical_cooling;\n'))
edit(MUT / "🧭️edit-rules/🦀️.rs", lines())
PRESENT = lambda text: text.replace('"adaptive".into()', f"{MODEL}::Present")
edit(MUT / "🧪️tests/🔬️unit/🦀️.rs", lines(change=PRESENT), swap("assert_eq!(cases.len(), 58,", "assert_eq!(cases.len(), 59,"))
# endregion 🧬️Mutation

# region 🚪️IO
BIN, TXT = ANY / "🚪️io/💾️binary/🧬️mutations", ANY / "🚪️io/📝️text/🧬️mutations"
edit(BIN / "📡️.protocol.semio", lambda text: text.rstrip("\n") + "\n\nrecord change-zone-mechanical-cooling tag=69\nfield zone-id\nfield new-mechanical-cooling\n")
edit(BIN / "🦀️.rs", arm("            Din16798Mutation::ChangeZoneComfortModel(p) => {\n"), arm("            TAG_CHANGE_ZONE_COMFORT_MODEL => {\n"))


def single(text):
    """Copies the import, the tag and the tag arm of the binary codec, leaving the arms copied above alone."""
    out = []
    for line in text.split("\n"):
        out.append(line)
        if line.startswith(("use semio_s_artifact_norm_din16798_mut_thermal::change_zone_comfort_model", "const TAG_CHANGE_ZONE_COMFORT_MODEL")) or line.strip().startswith("Din16798Mutation::ChangeZoneComfortModel(_)"):
            out.append(renamed(line))
    assert len(out) == text.count("\n") + 4, len(out) - text.count("\n") - 1
    return "\n".join(out)


edit(BIN / "🦀️.rs", single)
edit(TXT / "🦀️.rs", lines(5, change=PRESENT))

SQL = ANY / "🚪️io/🪶️sqlite/📸️snapshot"
COLUMN = "  mechanical_cooling TEXT NOT NULL CHECK (mechanical_cooling IN ('unknown','present','absent')),\n"
edit(SQL / "🗄️.sql", after("  vent_method TEXT NOT NULL, vent_system_logical_id TEXT NOT NULL,\n", COLUMN))
edit(SQL / "🦀️.rs",
     swap("Cell::Text(&z.vent_method),Cell::Text(&z.vent_system_id)],ZONE_FLOATS)", "Cell::Text(&z.vent_method),Cell::Text(&z.vent_system_id),Cell::Text(z.mechanical_cooling.as_str())],ZONE_FLOATS)"),
     swap('entities(database,"din16798_zone",24,ZONE_FLOATS,control)', 'entities(database,"din16798_zone",25,ZONE_FLOATS,control)'),
     swap("local_air_temperature_c:local_air_temperature.remove(&z.rowid).map(|row|row.real(1)).transpose()?", 'local_air_temperature_c:local_air_temperature.remove(&z.rowid).map(|row|row.real(1)).transpose()?,mechanical_cooling:crate::MechanicalCooling::parse(z.text(24)?).ok_or_else(||invalid("DIN16798 unsupported mechanical cooling"))?'),
     swap("SQLITE_SCHEMA,20,48,control)", "SQLITE_SCHEMA,20,49,control)"))
edit(SQL / "🛂️admission/🦀️.rs",
     swap("Text(19),Text(20)])?;\n", "Text(19),Text(20),Enumeration(27,crate::MechanicalCooling::NAMES)])?;\n"),
     swap("c[18],c[19],c[20]],ZONE_FLOATS)", "c[18],c[19],c[20],c[21]],ZONE_FLOATS)"),
     swap("SQLITE_SCHEMA,20,48,rows", "SQLITE_SCHEMA,20,49,rows"))
edit(SQL / "🟦️.ts",
     swap("z.ventMethod,z.ventSystemId],ZONE_FLOATS", "z.ventMethod,z.ventSystemId,mechanicalCooling(z.mechanicalCooling)],ZONE_FLOATS"),
     swap("entities(tables[1]!,24,ZONE_FLOATS", "entities(tables[1]!,25,ZONE_FLOATS"),
     swap("readBinary64(localAirTemperature.get(id)!,1,EFFECTIVENESS_FLOATS):null})", "readBinary64(localAirTemperature.get(id)!,1,EFFECTIVENESS_FLOATS):null,mechanicalCooling:mechanicalCooling(artifactSqliteText(z,24))})"),
     swap('function operation(value:string)', 'function mechanicalCooling(value:string):Din16798SqliteZone["mechanicalCooling"] {\n switch(value) {\n  case "unknown": case "present": case "absent": return value;\n  default: throw Error("DIN16798 unsupported mechanical cooling");\n }\n}\nfunction operation(value:string)'))
SEMANTIC = SQL / "🧪️tests/🧫️fixtures/🎛️semantic.json"
SIZES = json.loads(load(SEMANTIC))
OLD_SCHEMA, OLD_VALUES = SIZES["schemaBytes"], SIZES["cases"][0]["valueBytes"]
STATES = ("present", "absent")
SCHEMA, VALUES = OLD_SCHEMA + len(COLUMN.encode()), OLD_VALUES + sum(map(len, STATES))
edit(SEMANTIC, swap(f'"schemaBytes": {OLD_SCHEMA}', f'"schemaBytes": {SCHEMA}'), swap(f'"valueBytes": {OLD_VALUES}', f'"valueBytes": {VALUES}'), swap('"din16798_zone": 48,', '"din16798_zone": 49,'))
edit(SQL / "🧪️tests/🦀️.rs", swap("max_columns:48,", "max_columns:49,"), swap("max_columns:47,", "max_columns:48,", 2), swap('("columns",48)', '("columns",49)'))
edit(SQL / "🧪️tests/🟦️.ts", swap(f"toEqual({OLD_SCHEMA})", f"toEqual({SCHEMA})"), swap('"din16798_zone":48,', '"din16798_zone":49,'), swap("maxColumns:48}", "maxColumns:49}"), swap("maxColumns:47}", "maxColumns:48}"),
     swap("\"UPDATE din16798_zone SET occupants=4294967296 WHERE id=1\",", "\"UPDATE din16798_zone SET occupants=4294967296 WHERE id=1\",\"UPDATE din16798_zone SET mechanical_cooling='some' WHERE id=1\","))


def neutral(data):
    for zone, state in zip(data["zones"], STATES):
        zone["mechanicalCooling"] = state


edit(SQL / "🧪️tests/🧫️fixtures/🔣️.json", structured(neutral))
edit(SQL / "🧪️tests/🟦️.ts", swap(f'"valueBytes":{OLD_VALUES}', f'"valueBytes":{VALUES}'))
# endregion 🚪️IO

# region 🧫️Documents
ZONE = re.compile(r'^(\s*)"localAirTemperatureC": (null|-?[0-9.]+)(,?)$', re.M)


def documents(text):
    """Adds the unrecorded state behind every zone record and the empty field behind every zone patch."""
    def zone(m):
        if text[m.end():].lstrip().startswith('"clearLocalAirTemperatureC"'):
            return m[0]
        return f'{m[1]}"localAirTemperatureC": {m[2]},\n{m[1]}"mechanicalCooling": "unknown"{m[3]}'
    rows = ZONE.sub(zone, text).split("\n")
    for index in reversed(range(len(rows))):
        indent = rows[index][:len(rows[index]) - len(rows[index].lstrip())]
        if rows[index].startswith(f'{indent}"clearLocalAirTemperatureC":'):
            at = next(place for place in range(index, -1, -1) if rows[place].startswith(f'{indent}"ventSystemId":'))
            rows.insert(at + 1, f'{indent}"mechanicalCooling": null,')
    return "\n".join(rows)


def bare(node, at="$"):
    if isinstance(node, dict):
        if "comfortModel" in node and "ventSystemId" in node and "mechanicalCooling" not in node:
            yield at
        for key, value in node.items():
            yield from bare(value, f"{at}.{key}")
    elif isinstance(node, list):
        for index, value in enumerate(node):
            yield from bare(value, f"{at}[{index}]")


for file in sorted(FIX.rglob("*.json")):
    old = load(file)
    if '"localAirTemperatureC"' in old and '"comfortModel"' in old:
        new = documents(old)
        assert not list(bare(json.loads(new))), (file, list(bare(json.loads(new)))[:3])
        STAGED[file] = new
for file in sorted(ANY.rglob("*.json")):
    if "node_modules" not in file.parts and file.name != "cases.json":
        left = list(bare(json.loads(load(file))))
        assert not left, (file, left[:3])

SOURCE = FIX / "🧬️mutations" / LEAF / "✅apply"
BEFORE = json.loads(load(SOURCE / "🔣️.before.json"))
for file in sorted(SOURCE.iterdir()):
    text = load(file)
    if file.name.endswith("mutation.json"):
        text = renamed(text).replace('"adaptive"', '"present"')
    elif file.name.endswith("diff.json"):
        text = swap('"comfortModel": "adaptive"', '"comfortModel": null')(text)
        text = swap('"mechanicalCooling": null', '"mechanicalCooling": "present"')(text)
    elif file.name.endswith("after.json"):
        text = swap('"comfortModel": "adaptive"', f'"comfortModel": "{BEFORE["zones"][0]["comfortModel"]}"')(text)
        text = swap('"mechanicalCooling": "unknown"', '"mechanicalCooling": "present"')(text)
    json.loads(text)
    STAGED[FIX / "🧬️mutations" / renamed(LEAF) / "✅apply" / file.name] = text


def table(text):
    rows = text.split("\n")
    at = next(index for index, line in enumerate(rows) if line.startswith("zones ["))
    known = "local-thermal-comfort:REC]"
    assert known in rows[at], rows[at][-80:]
    rows[at] = rows[at].replace(known, "local-thermal-comfort:REC mechanical-cooling:ENUM]")
    stop = rows.index("}", at)
    for index in range(at + 1, stop):
        rows[index] += " unknown"
    return "\n".join(rows)


for file in sorted((ANY / "🖼️assets").glob("*/🗣️.dsl.semio")):
    edit(file, table)
# endregion 🧫️Documents

# region 🧪️Oracles
def oracle(data):
    seen = []

    def walk(node):
        if isinstance(node, dict):
            for value in node.values():
                walk(value)
        elif isinstance(node, list):
            names = [item if isinstance(item, str) else (item.get("mutationId") or item.get("id") or "") if isinstance(item, dict) else "" for item in node]
            if "clear-zone-local-air-temperature-c" in names:
                own = node[names.index("change-zone-comfort-model")]
                node.insert(names.index("clear-zone-local-air-temperature-c") + 1, json.loads(renamed(json.dumps(own, ensure_ascii=False))))
                seen.append(node)
            for item in node:
                walk(item)
    walk(data)
    assert len(seen) == 3, len(seen)


edit(ANY / "🔮️oracles/🔣️.json", structured(oracle))
VEC = ANY / "🧪️tests/🌬️mutate-din16798-1"


def listed(count):
    """Copies every comfort model row behind the next clear row of the local air temperature."""
    def step(text):
        rows = text.split("\n")
        own = [index for index, row in enumerate(rows) if "change-zone-comfort-model" in row]
        assert len(own) == count, (len(own), count)
        for index in reversed(own):
            at = next(place for place in range(index, len(rows)) if re.match(r'\s*(?:"|\| )clear-zone-local-air-temperature-c["\s]', rows[place]))
            rows.insert(at + 1, renamed(rows[index]))
        return "\n".join(rows)
    return step


edit(VEC / "🐍️.py", listed(2))
edit(VEC / "🥒️.feature", swap("69 kinds", "70 kinds", 2), listed(2))
edit(ANY / "📚️examples/🧪️tests/🚦️names/🐍️.py",
     swap('        adaptive = case["comfortModel"] == "adaptive"\n', '        adaptive, cooling = case["comfortModel"] == "adaptive", case["mechanicalCooling"]\n        aside = adaptive and cooling != "present"\n'),
     swap('("notApplicable" if met else "unverifiedBasis") if adaptive else', '("notApplicable" if met or cooling == "absent" else "unverifiedBasis") if aside else'),
     swap('        if not adaptive:\n            expected["adaptive"] = "notApplicable"\n        elif annex == "en":\n', '        if adaptive and annex == "de":\n            expected["temperature.hourly"] = "unverifiedBasis"\n        elif not aside:\n            expected["adaptive"] = "notApplicable"\n        else:\n'),
     swap('expected["adaptive"] = open_or_pass("adaptive") if centre - 4 <= case["tOpSummerC"] <= centre + 3 else "fail"', 'within = centre - 4 <= case["tOpSummerC"] <= centre + 3\n            expected["adaptive"] = "unverifiedBasis" if cooling == "unknown" else open_or_pass("adaptive") if within else "fail"'))
# endregion 🧪️Oracles

# region 🤝️Shared catalogues
def taxonomy(data):
    table = data["rows"]
    mine = [index for index, row in enumerate(table) if row["artifact"] == "🌬️din16798"]
    own = next(table[index] for index in mine if table[index]["module"] == LEAF)
    at = next(index for index in mine if table[index]["module"] > renamed(LEAF))
    table.insert(at, json.loads(renamed(json.dumps(own, ensure_ascii=False))))


edit(NORM / "🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v2/🔣️.json", structured(taxonomy))
edit(NORM / "🧪️tests/🧫️fixtures/🧭️payload-bindings/🧫️cases/🔣️.json", lambda text: re.sub(r'"din16798": (\d+),', lambda m: f'"din16798": {int(m[1]) + 1},', text, count=1))


def index(text):
    rows = text.split("\n")
    own = next(row for row in rows if "/din16798/mutation/change-zone-comfort-model/schema.json" in row)
    at = next(place for place, row in enumerate(rows) if "/din16798/mutation/change-zone-metabolic-rate/schema.json" in row)
    rows.insert(at, renamed(own))
    return "\n".join(rows)


edit(INDEX, index)
# endregion 🤝️Shared catalogues

# region ⚖️Checks
CHOICE = CHECKS / "🔀️comfort-choice"
STAGED[CHOICE / "🦀️.rs"] = '''//! 🔀️ Decides between the adaptive and the fixed comfort limits by the recorded mechanical cooling.
//!
//! 🔗️ EN 16798-1 Annex B.2 gives the adaptive limits for rooms without mechanical cooling; the German national annex assesses hourly temperatures either way.

use super::*;
use semio_s_artifact_norm_din16798_model::MechanicalCooling;

/// 🔀️ Applies the limits the recorded cooling calls for under the adaptive choice; while it is not recorded, the adaptive row and every exceeded fixed limit stay open.
pub(super) fn review_comfort_choice(annex: AnnexChoice, zone: &ZoneDocument, checks: Vec<CheckResult>, evaluate: impl FnOnce(&ZoneDocument) -> Vec<CheckResult>) -> Vec<CheckResult> {
    if ComfortModel::parse(&zone.comfort_model) != ComfortModel::Adaptive || zone.mechanical_cooling == MechanicalCooling::Absent {
        return checks;
    }
    let mut fixed_zone = zone.clone();
    fixed_zone.comfort_model = ComfortModel::FixedHvac.as_str().into();
    fixed_zone.hourly_comfort = None;
    let fixed = evaluate(&fixed_zone);
    if zone.mechanical_cooling == MechanicalCooling::Present { cooled(annex, zone, checks, fixed) } else { undecided(zone, checks, &fixed) }
}

/// ❄️ The rows of a mechanically cooled room: the fixed limits, with the hourly assessment kept under the German annex.
fn cooled(annex: AnnexChoice, zone: &ZoneDocument, checks: Vec<CheckResult>, fixed: Vec<CheckResult>) -> Vec<CheckResult> {
    let adaptive = format!("din16798-1.adaptive.{}", zone.id);
    let hourly = format!("din16798-1.temperature.hourly.{}", zone.id);
    let mut kept = checks.into_iter().find(|row| annex == AnnexChoice::De && row.id == hourly);
    fixed.into_iter().map(|row| {
        if row.id != adaptive {
            return row;
        }
        kept.take().unwrap_or_else(|| missing_inputs::restated(&row).not_applicable(loc(
            "The adaptive model is selected, but the room is recorded as mechanically cooled. The adaptive limits of Annex B.2 do not apply to it; the fixed limits are assessed instead.",
            "Das adaptive Modell ist gewählt, der Raum ist jedoch als maschinell gekühlt erfasst. Die adaptiven Grenzwerte nach Anhang B.2 gelten dafür nicht; stattdessen werden die festen Grenzwerte bewertet.",
        )).build())
    }).collect()
}

/// ❔️ The rows of a room without a recorded state: nothing is decided, and every limit it could break stays visible.
fn undecided(zone: &ZoneDocument, checks: Vec<CheckResult>, fixed: &[CheckResult]) -> Vec<CheckResult> {
    let adaptive = format!("din16798-1.adaptive.{}", zone.id);
    let record = || Remedy::advisory(zone_subject(zone, format!("zones[id={}].mechanicalCooling", zone.id)), loc(
        "Record whether the room is mechanically cooled.",
        "Erfassen, ob der Raum maschinell gekühlt wird.",
    ));
    checks.into_iter().map(|mut check| {
        if check.id == adaptive {
            check.status = CheckStatus::UnverifiedBasis;
            check.explanation = loc(
                format!("Whether the room is mechanically cooled is not recorded, so it is open whether the adaptive limits apply. {}", check.explanation.en),
                format!("Ob der Raum maschinell gekühlt wird, ist nicht erfasst; daher ist offen, ob die adaptiven Grenzwerte gelten. {}", check.explanation.de),
            );
            check.remedies = vec![record()];
            return check.citing(&[]);
        }
        let exceeded = fixed.iter().find(|row| check.status == CheckStatus::NotApplicable && row.id == check.id && row.status == CheckStatus::Fail);
        let Some(row) = exceeded else {
            return check;
        };
        missing_inputs::restated(&check).informative(row.computed).status(CheckStatus::UnverifiedBasis).explanation(loc(
            format!("The adaptive model is selected, but the limit for mechanically cooled rooms is not met: {} Whether the room is mechanically cooled is not recorded.", row.explanation.en),
            format!("Das adaptive Modell ist gewählt, der Grenzwert für maschinell gekühlte Räume ist jedoch nicht eingehalten: {} Ob der Raum maschinell gekühlt wird, ist nicht erfasst.", row.explanation.de),
        )).remedy(record()).build()
    }).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
'''
edit(CHECKS / "🔎️environment-check-entry/🦀️.rs", swap("comfort_choice::review_comfort_choice(zone, ", "comfort_choice::review_comfort_choice(doc.annex, zone, "))
OPEN, NONE, FAIL = "unverifiedBasis", "notApplicable", "fail"
SUMMER, WINTER = ("top.summer", "pmv.summer", "ppd.summer"), ("pmv.winter", "ppd.winter")


def rows(first, summer, winter):
    return {**first, **dict.fromkeys(SUMMER, summer), **dict.fromkeys(WINTER, winter)}


def case(name, annex, model, cooling, theta, summer, status):
    head = {"name": name, "annex": annex, "comfortModel": model, "mechanicalCooling": cooling, "thetaRmC": theta, "tOpSummerC": summer}
    body = ",\n".join(f"      {json.dumps(key)}: {json.dumps(value)}" for key, value in head.items())
    return "    {\n" + body + ',\n      "status": { ' + ", ".join(f"{json.dumps(key)}: {json.dumps(value)}" for key, value in status.items()) + " }\n    }"


ADAPTIVE, HOURLY = lambda state: {"adaptive": state}, {"temperature.hourly": OPEN}
STAGED[CHOICE / "cases.json"] = '{\n  "cases": [\n' + ",\n".join([
    case("adaptive-hides-nothing", "en", "adaptive", "unknown", 15, 24.5, rows(ADAPTIVE(OPEN), NONE, NONE)),
    case("adaptive-exceeds-the-fixed-limits", "en", "adaptive", "unknown", 22, 28.5, rows(ADAPTIVE(OPEN), OPEN, NONE)),
    case("adaptive-exceeds-every-limit", "en", "adaptive", "unknown", 15, 28.5, rows(ADAPTIVE(OPEN), OPEN, NONE)),
    case("german-adaptive-exceeds-the-fixed-limits", "de", "adaptive", "unknown", 22, 28.5, rows(HOURLY, OPEN, NONE)),
    case("uncooled-meets-the-adaptive-limits", "en", "adaptive", "absent", 22, 28.5, rows(ADAPTIVE(OPEN), NONE, NONE)),
    case("uncooled-exceeds-the-adaptive-limits", "en", "adaptive", "absent", 15, 28.5, rows(ADAPTIVE(FAIL), NONE, NONE)),
    case("german-uncooled-keeps-the-hourly-assessment", "de", "adaptive", "absent", 22, 28.5, rows(HOURLY, NONE, NONE)),
    case("cooled-exceeds-the-fixed-limits", "en", "adaptive", "present", 22, 28.5, rows(ADAPTIVE(NONE), FAIL, OPEN)),
    case("cooled-meets-the-fixed-limits", "en", "adaptive", "present", 10, 24.5, rows(ADAPTIVE(NONE), OPEN, OPEN)),
    case("german-cooled-is-judged-by-both", "de", "adaptive", "present", 22, 28.5, rows(HOURLY, FAIL, OPEN)),
    case("fixed-fails", "en", "fixed_hvac", "unknown", 22, 28.5, rows(ADAPTIVE(NONE), FAIL, OPEN)),
    case("german-fixed-meets-the-limits", "de", "fixed_hvac", "unknown", 22, 24.5, rows(ADAPTIVE(NONE), OPEN, OPEN)),
]) + "\n  ]\n}\n"
edit(CHOICE / "🧪️tests/🔬️unit/🦀️.rs",
     swap("//! 🧪️ The adaptive choice never turns an exceeded fixed limit into a silent row.", "//! 🧪️ The recorded mechanical cooling decides between the adaptive and the fixed limits, and no exceeded limit turns silent while it is not recorded."),
     swap("fn an_exceeded_fixed_limit_stays_visible_under_the_adaptive_model() {", "fn the_recorded_cooling_decides_which_comfort_limits_apply() {"),
     after('        document.zones[0].comfort_model = case["comfortModel"].as_str().unwrap().into();\n', f'        let cooling = {MODEL}::parse(case["mechanicalCooling"].as_str().unwrap()).unwrap();\n        document.zones[0].mechanical_cooling = cooling;\n'),
     swap('if expected == CheckStatus::UnverifiedBasis && case["comfortModel"] == "adaptive" && key != "adaptive" {', f'if expected == CheckStatus::UnverifiedBasis && case["comfortModel"] == "adaptive" && cooling == {MODEL}::Unknown && key != "temperature.hourly" {{'),
     swap('zones[id=zone-office].comfortModel"), "{name}: {id}");', 'zones[id=zone-office].mechanicalCooling"), "{name}: {id}");'))

edit(CHECKS / "🏠️zone-evaluation/🦀️.rs", swap(
    'let needs_system_evidence = doc.annex == AnnexChoice::De && usage == OccupancyType::Residential && zone.comfort_model.trim() != "fixed_hvac_seasonal_operating";',
    'let confirmed = zone.comfort_model.trim() == "fixed_hvac_seasonal_operating" && zone.mechanical_cooling != semio_s_artifact_norm_din16798_model::MechanicalCooling::Absent;\n        let needs_system_evidence = doc.annex == AnnexChoice::De && usage == OccupancyType::Residential && !confirmed;'))

COMPLIANCE = ANY / "🧬️schema/🧪️tests/⚖️compliance/🦀️.rs"
ABSENT = f"    doc.zones[0].mechanical_cooling = {MODEL}::Absent;\n"
edit(COMPLIANCE,
     after("    doc.zones[0].comfort_model = ComfortModel::Adaptive.as_str().into();\n", ABSENT, 2),
     swap('                "operation" => if s == "nonResidentialPurge"', '                "mechanicalCooling" => if s == "present" { "absent" } else { "present" }.into(),\n                "operation" => if s == "nonResidentialPurge"'),
     swap('        "clothingClo" => {\n            let Some(id)', '        "mechanicalCooling" => zone_id_from_leaf_path(path).and_then(|id| doc.zones.iter().find(|zone| zone.id == id))\n            .is_none_or(|zone| ComfortModel::parse(&zone.comfort_model) == ComfortModel::Adaptive),\n        "clothingClo" => {\n            let Some(id)'))
# endregion ⚖️Checks

# region 🖥️Views
edit(ANY / "✏️editor/🏷️field-meta/🦀️.rs", after('        "localAirTemperatureC" => Some(FieldSpec::quantity("Local air temperature", "Örtliche Lufttemperatur", UnitId::Celsius)),\n',
     '        "mechanicalCooling" => Some(FieldSpec::choice("Mechanical cooling", "Maschinelle Kühlung", &[\n' + "".join(f'                NormFieldChoice {{ value: "{wire}", label_en: "{en}", label_de: "{de}" }},\n' for wire, (en, de) in OPTIONS.items()) + "            ])),\n"))
edit(ANY / "✏️editor/🏷️field-meta/🧪️tests/🔬️unit/🦀️.rs",
     swap('"zones[id=zone-office].comfortModel"] {', '"zones[id=zone-office].comfortModel", "zones[id=zone-office].mechanicalCooling"] {'),
     after('    assert_eq!(modes, ["fixed_hvac", "fixed_hvac_seasonal_operating", "fixed_hvac_personal_fan", "adaptive"]);\n',
           f'    let states: Vec<&str> = din16798_field_meta("zones[id=zone-office].mechanicalCooling").and_then(|m| m.choices().map(|c| c.iter().map(|x| x.value).collect())).expect("mechanical cooling choices");\n    assert_eq!(states, {MODEL}::NAMES);\n'))
edit(ANY / "🖐️handcrafted/🪟️windows/🌡️comfort-chart/🦀️.rs", swap('["comfortCategory", "comfortModel", "tOpWinterC", "tOpSummerC"]', '["comfortCategory", "comfortModel", "mechanicalCooling", "tOpWinterC", "tOpSummerC"]'))
edit(ANY / "🎬️scene/📈️diagrams/🌡️comfort/🦀️.rs",
     swap("    let adaptive = checks::ComfortModel::parse(&zone.comfort_model) == checks::ComfortModel::Adaptive;\n", f"    let adaptive = checks::ComfortModel::parse(&zone.comfort_model) == checks::ComfortModel::Adaptive && zone.mechanical_cooling != {MODEL}::Present;\n"))
# endregion 🖥️Views

if sys.argv[1] == "--go":
    for path, text in STAGED.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
print(f"{len(STAGED)} files {'written' if sys.argv[1] == '--go' else 'prepared'}")
