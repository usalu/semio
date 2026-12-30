"""🌬️ Adds the optional local air temperature of a zone to DIN EN 16798: schema, twins, two mutations, IO, draught check, tests and fixtures.

usage: python3 -I din16798-local-air-temperature.py [--check | --go] <repository root>
Every replacement is prepared in memory first; one missing anchor writes nothing. A tree that already has the field is refused.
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
if "localAirTemperatureC" in (ANY / "🧬️schema/📸️snapshot/🔣️.json").read_text(encoding="utf-8"):
    sys.exit("refused: the field is already there")
STAGED = {}


def load(path):
    return STAGED[path] if path in STAGED else path.read_text(encoding="utf-8")


NAMES = [
    ("ZoneVentilationEffectiveness", "ZoneLocalAirTemperatureC"), ("zone-ventilation-effectiveness", "zone-local-air-temperature-c"),
    ("zone_ventilation_effectiveness", "zone_local_air_temperature_c"), ("ZONE_VENTILATION_EFFECTIVENESS", "ZONE_LOCAL_AIR_TEMPERATURE_C"),
    ("Zone Ventilation Effectiveness", "Zone Local Air Temperature"),
    ("ventilationEffectiveness", "localAirTemperatureC"), ("VentilationEffectiveness", "LocalAirTemperatureC"),
    ("ventilation_effectiveness", "local_air_temperature_c"), ("ventilation-effectiveness", "local-air-temperature-c"),
    ("Ventilation Effectiveness", "Local Air Temperature"), ("ventilation effectiveness", "local air temperature"),
    ("Ventilation effectiveness", "Local air temperature"), ("Lüftungseffektivität", "Örtliche Lufttemperatur"),
]


def renamed(text):
    for old, new in NAMES:
        text = text.replace(old, new)
    return text


def edit(path, *steps):
    text = load(path)
    for step in steps:
        text = step(text)
    STAGED[path] = text


def swap(old, new, count=1):
    def step(text):
        assert text.count(old) == count, (text.count(old), old[:120])
        return text.replace(old, new)
    return step


def after(anchor, addition):
    return swap(anchor, anchor + addition)


def rows(count, pattern="", change=lambda text: text, runs=1):
    """Copies every run of `count` effectiveness lines followed by its `count` reference lines behind the run, renamed."""
    names = re.compile(r"ventilation[_-]?effectiveness", re.I)
    reference = re.compile(r"effectiveness[_-]?reference", re.I)

    def step(text):
        lines, out, at, found = text.split("\n"), [], 0, 0
        while at < len(lines):
            run = lines[at : at + 2 * count]
            if len(run) == 2 * count and all(names.search(line) and not reference.search(line) and pattern in line for line in run[:count]) and all(reference.search(line) for line in run[count:]):
                last = run[-1]
                run[-1] = last if last.rstrip().endswith((",", ";", "}")) or not last.strip().startswith('"') else last + ","
                out += run + change(renamed("\n".join(run[:count]))).split("\n")
                if run[-1] != last:
                    out[-1] = out[-1].rstrip(",")
                at, found = at + 2 * count, found + 1
            else:
                out.append(lines[at])
                at += 1
        assert found == runs, (found, runs, count, pattern)
        return "\n".join(out)
    return step


# region 🧬️Schema
LABEL = {"en": "Local air temperature t_a,l", "de": "Örtliche Lufttemperatur t_a,l"}
FIELD = '''        "localAirTemperatureC": {
          "oneOf": [
            {
              "type": "number"
            },
            {
              "type": "null"
            }
          ],
          "x-semio-ui": {
            "widget": "stepper",
            "label": {
              "en": "%(en)s",
              "de": "%(de)s"
            },
            "description": {
              "en": "Air temperature where the occupants sit or stand, for the draught rate (ISO 7730, 20 °C to 26 °C). Without it the draught rate is only estimated with the operative temperature and stays open.",
              "de": "Lufttemperatur am Aufenthaltsort der Personen für die Zugluftrate (ISO 7730, 20 °C bis 26 °C). Ohne sie wird die Zugluftrate nur mit der operativen Temperatur geschätzt und bleibt offen."
            },
            "unit": "°C",
            "step": 0.5,
            "precision": 1
          }
        }''' % LABEL


def snapshot_schema(text):
    at = text.index('        "ventilationEffectivenessReference": {')
    end = text.index("\n        }\n", at) + len("\n        }")
    return text[:end] + ",\n" + FIELD + text[end:]


SNAP, DIFF = ANY / "🧬️schema/📸️snapshot", ANY / "🧬️schema/🔺️diff"
READ = lambda key, kind: f"{key}: normWireDefault(normWireNullable({kind}), () => null)"
edit(SNAP / "🔣️.json", snapshot_schema)
edit(SNAP / "🦀️.rs",
     after("    pub ventilation_effectiveness_reference: Option<String>,\n", "    /// 🌡️ Air temperature at the occupants' place for the ISO 7730 draught rate; `None` leaves the draught verdict open.\n    pub local_air_temperature_c: Option<f64>,\n"),
     after("            ventilation_effectiveness_reference: None,\n", "            local_air_temperature_c: None,\n"))
edit(SNAP / "🔗️.graphql", rows(1))
edit(SNAP / "🛰️.proto", rows(1, change=lambda text: text.replace("= 25;", "= 27;")))
edit(SNAP / "🟦️.ts", rows(1), after(READ("ventilationEffectivenessReference", "normWireString"), ", " + READ("localAirTemperatureC", "normWireNumber")))


def diff_schema(text):
    start, end = text.index('        "ventilationEffectiveness": {'), text.index('        "ventilationEffectivenessReference": {')
    tail = text.index("\n        }\n", text.index('        "clearVentilationEffectivenessReference": {')) + len("\n        }")
    return text[:tail] + ",\n" + renamed(text[start:end]).rstrip().rstrip(",") + text[tail:]


edit(DIFF / "🔣️.json", diff_schema)
edit(DIFF / "🔗️.graphql", rows(2))
edit(DIFF / "🛰️.proto", rows(2, change=lambda text: text.replace("= 27;", "= 31;").replace("= 28;", "= 32;")))
edit(DIFF / "🟦️.ts", rows(2), after(READ("clearVentilationEffectivenessReference", "normWireBoolean"), ", " + READ("localAirTemperatureC", "normWireNumber") + ", " + READ("clearLocalAirTemperatureC", "normWireBoolean")))
edit(DIFF / "🦀️.rs", after("ventilation_effectiveness_reference: String => clear_ventilation_effectiveness_reference", ", local_air_temperature_c: f64 => clear_local_air_temperature_c"))
# endregion 🧬️Schema

# region 🧬️Mutations
for verb, tag, new in (("change", 60, 67), ("clear", 61, 68)):
    source = MUT / f"🌡️{verb}-zone-ventilation-effectiveness"
    for file in sorted(source.rglob("*")):
        if file.is_file():
            target = MUT / f"🌡️{verb}-zone-local-air-temperature-c" / file.relative_to(source)
            text = renamed(load(file)).replace(f'"binaryTag": {tag}', f'"binaryTag": {new}')
            STAGED[target] = text

def aggregate(text):
    tail = text.index('        "ClearZoneVentilationEffectivenessReference": {')
    start = text.rindex("    {\n", 0, text.index('"ChangeZoneVentilationEffectiveness"'))
    end = text.rindex("    {\n", 0, text.index('"ChangeZoneVentilationEffectivenessReference"'))
    close = text.index("\n    }", tail) + len("\n    }")
    return text[:close] + ",\n" + renamed(text[start:end]).rstrip().rstrip(",") + text[close:]


edit(MUT / "🔣️.json", aggregate)
edit(MUT / "🔗️.graphql", after(" clear_zone_ventilation_effectiveness_reference", " change_zone_local_air_temperature_c clear_zone_local_air_temperature_c"))


def union(text):
    old = "  | { ClearZoneVentilationEffectivenessReference: ClearZoneVentilationEffectivenessReference };"
    assert text.count(old) == 1
    return text.replace(old, old[:-1] + "\n  | { ChangeZoneLocalAirTemperatureC: ChangeZoneLocalAirTemperatureC }\n  | { ClearZoneLocalAirTemperatureC: ClearZoneLocalAirTemperatureC };")


edit(MUT / "🟦️.ts", rows(2, pattern="import"), rows(2, pattern=": parse"), union)
edit(MUT / "🦀️.rs", after("change_zone_ventilation_effectiveness_reference, clear_zone_ventilation_effectiveness_reference", ", change_zone_local_air_temperature_c, clear_zone_local_air_temperature_c"),
     rows(2, runs=2))
edit(MUT / "🗺️zones/🦀️.rs",
     swap("change_zone_ventilation_effectiveness, change_zone_ventilation_effectiveness_reference,", "change_zone_local_air_temperature_c, change_zone_ventilation_effectiveness, change_zone_ventilation_effectiveness_reference,"),
     swap("clear_zone_ventilation_effectiveness, clear_zone_ventilation_effectiveness_reference}", "clear_zone_local_air_temperature_c, clear_zone_ventilation_effectiveness, clear_zone_ventilation_effectiveness_reference}"))
edit(MUT / "🗺️zones-evidence/🦀️.rs", rows(4))
edit(MUT / "🧭️edit-rules/🦀️.rs", rows(2))
edit(MUT / "🧪️tests/🔬️unit/🦀️.rs", rows(2, change=lambda text: text.replace("0.8 }", "23.5 }")),
     swap('    base.zones[0].ventilation_effectiveness_reference = Some("previous".into());\n', '    base.zones[0].ventilation_effectiveness_reference = Some("previous".into());\n    base.zones[0].local_air_temperature_c = Some(22.5);\n', 2),
     swap("assert_eq!(cases.len(), 56,", "assert_eq!(cases.len(), 58,"))
# endregion 🧬️Mutations

# region 🚪️IO
BIN = ANY / "🚪️io/💾️binary/🧬️mutations"
edit(BIN / "📡️.protocol.semio", lambda text: text.rstrip("\n") + "\n\nrecord change-zone-local-air-temperature-c tag=67\nfield zone-id\nfield new-local-air-temperature-c\n\nrecord clear-zone-local-air-temperature-c tag=68\nfield zone-id\n")


def arms(first, last, stop):
    """Copies the change and clear arms of the effectiveness behind the arms of its reference."""
    def step(text):
        a, b = text.index(first), text.index(last)
        c = text.index(stop, b)
        return text[:c] + renamed(text[a:b]) + text[c:]
    return step


edit(BIN / "🦀️.rs", rows(2, runs=3),
     arms("            Din16798Mutation::ChangeZoneVentilationEffectiveness(p) => {", "            Din16798Mutation::ChangeZoneVentilationEffectivenessReference(p) => {", "        }\n        Ok(out)"),
     arms("            TAG_CHANGE_ZONE_VENTILATION_EFFECTIVENESS => {", "            TAG_CHANGE_ZONE_VENTILATION_EFFECTIVENESS_REFERENCE => {", '            other => Err(malformed("op tag"'))
edit(ANY / "🚪️io/📝️text/🧬️mutations/🦀️.rs", rows(2, runs=4, change=lambda text: text.replace("0.8 }", "23.5 }")))

SQL = ANY / "🚪️io/🪶️sqlite/📸️snapshot"
TABLE = "din16798_zone_local_air_temperature"


def reading(text):
    old = "ventilationEffectivenessReference:effectivenessReference.has(id)?artifactSqliteText(effectivenessReference.get(id)!,1):null});effectiveness.delete(id);effectivenessReference.delete(id)}"
    assert text.count(old) == 1
    return text.replace(old, old.replace(":null})", ":null,localAirTemperatureC:localAirTemperature.has(id)?readBinary64(localAirTemperature.get(id)!,1,EFFECTIVENESS_FLOATS):null})")[:-1] + ";localAirTemperature.delete(id)}")


def table(text):
    found = re.search(r"CREATE TABLE din16798_zone_effectiveness \(.*?\n\);", text, re.S)
    end = "\n" if text.endswith("\n") else ""
    return text.rstrip("\n") + "\n" + found[0].replace("din16798_zone_effectiveness", TABLE) + end


edit(SQL / "🗄️.sql", table)
edit(SQL / "🟦️.ts",
     rows(1, pattern="await write", change=lambda text: text.replace("din16798_zone_effectiveness", TABLE)),
     after("effectivenessReference=await entities(tables[18]!,2,[],options)", ",localAirTemperature=await entities(tables[19]!,2,EFFECTIVENESS_FLOATS,options)"),
     swap('\n if(effectiveness.size||effectivenessReference.size)throw Error("DIN16798 ventilation effectiveness has a foreign zone");', '\n if(effectiveness.size||effectivenessReference.size)throw Error("DIN16798 ventilation effectiveness has a foreign zone");\n if(localAirTemperature.size)throw Error("DIN16798 local air temperature has a foreign zone");'))
edit(SQL / "🦀️.rs",
     after('out.insert_key_float("din16798_zone_effectiveness_reference",id,&[Cell::Text(value)],&[])?; }\n', f'            if let Some(value) = z.local_air_temperature_c {{ out.insert_key_float("{TABLE}",id,&[Cell::Real(value)],EFFECTIVENESS_FLOATS)?; }}\n'),
     after("+usize::from(zone.ventilation_effectiveness_reference.is_some())", "+usize::from(zone.local_air_temperature_c.is_some())"),
     after("if zone.ventilation_effectiveness.is_some(){bound.add(16384)?;}", "if zone.local_air_temperature_c.is_some(){bound.add(16384)?;}"),
     swap("SQLITE_SCHEMA,19,48,control)", "SQLITE_SCHEMA,20,48,control)"),
     after('let mut effectiveness_reference=entities(database,"din16798_zone_effectiveness_reference",2,&[],control)?;\n', f'        let mut local_air_temperature=entities(database,"{TABLE}",2,EFFECTIVENESS_FLOATS,control)?;\n'),
     after("ventilation_effectiveness_reference:effectiveness_reference.remove(&z.rowid).map(|row|{let text=row.text(1)?;reconstruct_text(control,text)}).transpose()?", ",local_air_temperature_c:local_air_temperature.remove(&z.rowid).map(|row|row.real(1)).transpose()?"),
     after('return Err(invalid("DIN16798 ventilation effectiveness has a foreign zone"));}\n', '        if !local_air_temperature.is_empty(){return Err(invalid("DIN16798 local air temperature has a foreign zone"));}\n'))
edit(SQL / "🛂️admission/🦀️.rs",
     swap('(25,"din16798_zone_effectiveness_reference")]', f'(25,"din16798_zone_effectiveness_reference"),(26,"{TABLE}")]'),
     swap("if index==24{", "if index!=25{"), swap("for index in [24,25]{", "for index in [24,25,26]{"), swap("SQLITE_SCHEMA,19,48,rows", "SQLITE_SCHEMA,20,48,rows"))

DDL = load(SQL / "🗄️.sql")
OLD_SIZE = json.loads(load(SQL / "🧪️tests/🧫️fixtures/🎛️semantic.json"))["schemaBytes"]
SIZE = OLD_SIZE + len(DDL[DDL.index(f"CREATE TABLE {TABLE}"):].strip(" \n;").encode()) + len(TABLE)
WIDTH = '"din16798_zone_effectiveness_reference":2'
edit(SQL / "🧪️tests/🧫️fixtures/🎛️semantic.json", swap(str(OLD_SIZE), str(SIZE)), after('"din16798_zone_effectiveness_reference": 2,', f'\n    "{TABLE}": 4,'))
edit(SQL / "🧪️tests/🦀️.rs", swap("max_tables:19,", "max_tables:20,"), swap("max_tables:18,", "max_tables:19,"), swap('("tables",19)', '("tables",20)'),
     swap("""fn ventilation_effectiveness_independent_presence_roundtrips_native_sqlite_and_binary() {
    for (factor, reference) in [(None,None),(Some(0.8),None),(None,Some("design report")),(Some(1.2),Some("measurement"))] {""",
          """fn optional_zone_records_independent_presence_roundtrips_native_sqlite_and_binary() {
    for (factor, reference, air) in [(None,None,None),(Some(0.8),None,None),(None,Some("design report"),None),(None,None,Some(23.5)),(Some(1.2),Some("measurement"),Some(0.0))] {"""),
     after("        snapshot.zones[0].ventilation_effectiveness_reference=reference.map(str::to_owned);\n", "        snapshot.zones[0].local_air_temperature_c=air;\n"))
edit(SQL / "🧪️tests/🟦️.ts",
     swap(f"toEqual({OLD_SIZE})", f"toEqual({SIZE})"), after(WIDTH, f',"{TABLE}":4'),
     swap("maxTables:19,", "maxTables:20,"), swap("expect(database.tables.length).toBe(19)", "expect(database.tables.length).toBe(20)"), swap("maxTables:18}", "maxTables:19}"),
     after("ventilationEffectiveness:null,ventilationEffectivenessReference:null,", "localAirTemperatureC:null,"),
     swap('for(const [factor,reference] of [[null,null],[0.8,null],[null,"design report"],[1.2,"measurement"]] as const){', 'for(const [factor,reference,air] of [[null,null,null],[0.8,null,null],[null,"design report",null],[null,null,23.5],[1.2,"measurement",0]] as const){'),
     swap("ventilationEffectivenessReference:reference},", "ventilationEffectivenessReference:reference,localAirTemperatureC:air},"),
     after("expected.zones[0]!.ventilationEffectivenessReference=reference;", "expected.zones[0]!.localAirTemperatureC=air===null?null:binary64(air);"),
     after("toEqual(reference===null?[]:[{value:reference}]);", f'expect(db.query("SELECT value FROM {TABLE}").all()).toEqual(air===null?[]:[{{value:air}}]);'))
edit(SQL / "🟦️.ts", swap('|"ventilationEffectiveness"|', '|"ventilationEffectiveness"|"localAirTemperatureC"|'), after("ventilationEffectiveness:Binary64|null", ";localAirTemperatureC:Binary64|null"), reading)
# endregion 🚪️IO

# region 🧫️Documents
NULLS = re.compile(r'^(\s*)"ventilationEffectivenessReference": (null|"[^"\n]*")(,?)$', re.M)
CLEARS = re.compile(r'^(\s*)"clearVentilationEffectivenessReference": (null|true|false)(,?)$', re.M)


def documents(text):
    """Adds the empty field behind every zone record, and field and clear flag behind every zone patch."""
    patch = CLEARS.search(text) is not None
    text = CLEARS.sub(lambda m: f'{m[1]}"clearVentilationEffectivenessReference": {m[2]},\n{m[1]}"localAirTemperatureC": null,\n{m[1]}"clearLocalAirTemperatureC": null{m[3]}', text)

    def zone(m):
        follows = text[m.end():].lstrip()
        return m[0] if patch and follows.startswith('"clearVentilationEffectivenessReference"') else f'{m[1]}"ventilationEffectivenessReference": {m[2]},\n{m[1]}"localAirTemperatureC": null{m[3]}'
    return NULLS.sub(zone, text)


for file in sorted(FIX.rglob("*.json")):
    old = load(file)
    if '"ventilationEffectivenessReference"' in old:
        new = documents(old)
        json.loads(new)
        STAGED[file] = new

VALUE = '"ventilationEffectiveness": 0.8'
for verb, scenes in (("change", ("✅apply", "🟰noop")), ("clear", ("✅apply", "⏸️absent"))):
    for scene in scenes:
        source = FIX / "🧬️mutations" / f"🌡️{verb}-zone-ventilation-effectiveness" / scene
        target = FIX / "🧬️mutations" / f"🌡️{verb}-zone-local-air-temperature-c" / scene
        for file in sorted(source.iterdir()):
            text = load(file)
            if file.name.endswith("mutation.json"):
                text = renamed(text).replace("0.8", "23.5")
            elif VALUE in text:
                text = text.replace(VALUE, '"ventilationEffectiveness": null').replace('"localAirTemperatureC": null', '"localAirTemperatureC": 23.5')
            if '"clearVentilationEffectiveness": true' in text:
                text = text.replace('"clearVentilationEffectiveness": true', '"clearVentilationEffectiveness": null').replace('"clearLocalAirTemperatureC": null', '"clearLocalAirTemperatureC": true')
            json.loads(text)
            STAGED[target / file.name] = text
# endregion 🧫️Documents

# region 🧪️Oracles
def oracle(text):
    data = json.loads(text)
    seen = []

    def walk(node):
        if isinstance(node, dict):
            for key, value in node.items():
                walk(value)
        elif isinstance(node, list):
            names = [item if isinstance(item, str) else (item.get("mutationId") or item.get("id") or "") if isinstance(item, dict) else "" for item in node]
            if "clear-zone-ventilation-effectiveness-reference" in names:
                at = names.index("clear-zone-ventilation-effectiveness-reference") + 1
                pair = [node[names.index(f"{verb}-zone-ventilation-effectiveness")] for verb in ("change", "clear")]
                node[at:at] = json.loads(renamed(json.dumps(pair, ensure_ascii=False)))
                seen.append(at)
            for item in node:
                walk(item)
    walk(data)
    assert len(seen) == 3, seen
    out = json.dumps(data, ensure_ascii=False, indent=2) + "\n"
    assert json.dumps(json.loads(text), ensure_ascii=False, indent=2) + "\n" == text, "layout"
    return out


edit(ANY / "🔮️oracles/🔣️.json", oracle)
VEC = ANY / "🧪️tests/🌬️mutate-din16798-1"
edit(VEC / "🐍️.py", rows(2, runs=3))
edit(VEC / "🥒️.feature", swap("67 kinds", "69 kinds", 2))
# endregion 🧪️Oracles
edit(VEC / "🥒️.feature", rows(2, runs=3))

# region 🤝️Shared catalogues
def taxonomy(text):
    data = json.loads(text)
    table = data["rows"]
    for verb, before in (("change", "🌡️change-zone-local-thermal-comfort"), ("clear", "🌡️clear-zone-ventilation-effectiveness")):
        own = next(row for row in table if row["artifact"] == "🌬️din16798" and row["module"] == f"🌡️{verb}-zone-ventilation-effectiveness")
        at = next(index for index, row in enumerate(table) if row["artifact"] == "🌬️din16798" and row["module"] == before)
        table.insert(at, json.loads(renamed(json.dumps(own, ensure_ascii=False))))
    return json.dumps(data, ensure_ascii=False, indent=2) + "\n"


edit(NORM / "🧪️tests/🧫️fixtures/📇️mutation-leaf-taxonomy-v2/🔣️.json", taxonomy)
edit(NORM / "🧪️tests/🧫️fixtures/🧭️payload-bindings/🧫️cases/🔣️.json", lambda text: re.sub(r'"din16798": (\d+),', lambda m: f'"din16798": {int(m[1]) + 2},', text, count=1))


def index(text):
    lines = text.split("\n")
    for verb in ("change", "clear"):
        own = next(line for line in lines if f"/din16798/mutation/{verb}-zone-ventilation-effectiveness/schema.json" in line)
        at = next(i for i, line in enumerate(lines) if f"/din16798/mutation/{verb}-zone-local-thermal-comfort/schema.json" in line)
        lines.insert(at, renamed(own))
    return "\n".join(lines)


edit(INDEX, index)
# endregion 🤝️Shared catalogues

# region ⚖️Checks
def draught_text(text):
    a = text.index('            format!("Estimated DR {dr:.1} %')
    b = text.index("        ));\n    if dr > limit {", a)
    body = '''            if recorded { format!("DR {dr:.1} % at a local air temperature of {t:.1} °C, v={speed:.2} m/s and turbulence {turbulence:.0} %. Category limit {limit:.0} %.") } else { format!("The local air temperature is not recorded. Estimated DR {dr:.1} % at v={speed:.2} m/s and turbulence {turbulence:.0} % with the operative design temperature of {t:.1} °C. Category limit {limit:.0} %.") },
            if recorded { format!("Zugluftrate {dr:.1} % bei einer örtlichen Lufttemperatur von {t:.1} °C, v={speed:.2} m/s und Turbulenzgrad {turbulence:.0} %. Kategoriegrenzwert {limit:.0} %.") } else { format!("Die örtliche Lufttemperatur ist nicht erfasst. Geschätzte Zugluftrate {dr:.1} % bei v={speed:.2} m/s und Turbulenzgrad {turbulence:.0} % mit der operativen Auslegungstemperatur von {t:.1} °C. Kategoriegrenzwert {limit:.0} %.") },
'''
    text = text[:a] + body + text[b:]
    return swap("        ));\n    if dr > limit {\n        let maximum_speed = maximum_air_speed_for_draught", "        ));\n    if !recorded {\n        out.push(bd.status(CheckStatus::UnverifiedBasis).build());\n        return;\n    }\n    if dr > limit {\n        let maximum_speed = maximum_air_speed_for_draught")(text)


edit(ANY / "✏️editor/🏷️field-meta/🦀️.rs", after('        "ventilationEffectivenessReference" => Some(FieldSpec::new("Ventilation effectiveness reference", "Nachweis der Lüftungseffektivität")),\n',
     '        "localAirTemperatureC" => Some(FieldSpec::quantity("Local air temperature", "Örtliche Lufttemperatur", UnitId::Celsius)),\n'))
edit(CHECKS / "🏠️zone-evaluation/🦀️.rs",
     swap("    let t = zone.t_op_summer_c;\n    let speed = zone.air_speed_m_s;\n    let turbulence", "    let t = zone.local_air_temperature_c.unwrap_or(zone.t_op_summer_c);\n    let speed = zone.air_speed_m_s;\n    let turbulence"),
     swap("    let Some(dr) = draught_rate_percent(t, speed, turbulence) else {", """    let recorded = zone.local_air_temperature_c.is_some();
    if !recorded {
        bd = bd.remedy(Remedy::advisory(zone_subject(zone, path("localAirTemperatureC")), loc(
            "Enter the air temperature at the occupants' place.",
            "Lufttemperatur am Aufenthaltsort der Personen eintragen.",
        )));
    }
    let Some(dr) = draught_rate_percent(t, speed, turbulence) else {"""),
     draught_text)
edit(CHECKS / "🔓️open-limits/🦀️.rs", swap('"Unverified basis: the local air temperature is assumed, not recorded.", "Ungeprüfte Grundlage: die örtliche Lufttemperatur ist angenommen, nicht erfasst."', '"Unverified basis: the category limit awaits a check against EN 16798-1.", "Ungeprüfte Grundlage: der Kategoriegrenzwert ist noch gegen EN 16798-1 zu prüfen."'))
edit(CHECKS / "🔓️open-limits/🧪️tests/🔬️unit/🦀️.rs",
     swap('draught.explanation.en.contains("assumed, not recorded") && draught.explanation.de.contains("angenommen, nicht erfasst"));\n}\n', """draught.explanation.en.contains("not recorded") && draught.explanation.de.contains("nicht erfasst"));
}

#[test]
fn the_draught_rate_is_judged_only_at_a_recorded_local_air_temperature() {
    let mut document = Din16798Snapshot::compliant_office();
    let id = "din16798-1.draught.zone-office";
    for speed in [0.1, 0.35] {
        document.zones[0].local_air_temperature_c = None;
        document.zones[0].air_speed_m_s = speed;
        let missing = row(&document, id);
        assert_eq!(missing.status, CheckStatus::UnverifiedBasis, "{speed}");
        assert_eq!(missing.utilization > 1.0, speed > 0.1, "{speed}");
        assert!(missing.remedies.len() == 1 && missing.remedies[0].target.path.ends_with("localAirTemperatureC"), "{speed}");
        document.zones[0].local_air_temperature_c = Some(24.5);
        let judged = row(&document, id);
        assert_eq!(judged.computed.value.to_bits(), missing.computed.value.to_bits(), "{speed}");
        assert_eq!(judged.status, if speed > 0.1 { CheckStatus::Fail } else { CheckStatus::UnverifiedBasis }, "{speed}");
    }
    document.zones[0].air_speed_m_s = 0.1;
    let warm = row(&document, id);
    assert!(warm.explanation.en.contains("Unverified basis: the category limit") && warm.explanation.de.contains("Ungeprüfte Grundlage: der Kategoriegrenzwert"));
    document.zones[0].local_air_temperature_c = Some(21.0);
    assert!(row(&document, id).computed.value > warm.computed.value, "cooler air raises the draught rate");
    document.zones[0].local_air_temperature_c = Some(19.0);
    let outside = row(&document, id);
    assert!(outside.status == CheckStatus::UnverifiedBasis && outside.explanation.en.contains("between 20 and 26 °C"));
}
"""))
CASES = CHECKS / "🕳️missing-inputs/cases.json"
DRAUGHT = '"check": "din16798-1.draught.zone-office", "status": "unverifiedBasis", "field": '
edit(CASES,
     swap('"set": { "airSpeedMS": 0 }, ' + DRAUGHT, '"set": { "airSpeedMS": 0, "localAirTemperatureC": 24.5 }, ' + DRAUGHT),
     swap('"set": { "airSpeedMS": 0.05 }, ' + DRAUGHT + 'null },\n', '"set": { "airSpeedMS": 0.05, "localAirTemperatureC": 24.5 }, ' + DRAUGHT + 'null },\n'
          '    { "name": "local-air-temperature-missing", "set": {}, ' + DRAUGHT + '"zones[id=zone-office].localAirTemperatureC" },\n'
          '    { "name": "local-air-temperature-missing-high-estimate", "set": { "airSpeedMS": 0.35 }, ' + DRAUGHT + '"zones[id=zone-office].localAirTemperatureC" },\n'
          '    { "name": "local-air-temperature-recorded-fails", "set": { "airSpeedMS": 0.35, "localAirTemperatureC": 24.5 }, ' + DRAUGHT.replace("unverifiedBasis", "fail") + '"zones[id=zone-office].airSpeedMS" },\n'))
edit(CHECKS / "🕳️missing-inputs/🧪️tests/🔬️unit/🦀️.rs",
     after('zone.ventilation_effectiveness_reference = Some(text()),\n', '        "localAirTemperatureC" => zone.local_air_temperature_c = Some(number()),\n'),
     after('    air_speed_still_air => "air-speed-still-air",\n', '    local_air_temperature_missing => "local-air-temperature-missing",\n    local_air_temperature_missing_high_estimate => "local-air-temperature-missing-high-estimate",\n    local_air_temperature_recorded_fails => "local-air-temperature-recorded-fails",\n'))
LAWS = ANY / "🧬️schema/🧪️tests/⚖️compliance"
edit(LAWS / "🦀️.rs",
     swap("    doc.zones[0].air_speed_m_s = 0.35;\n    let report = check_full_environment(&doc);\n    let d = ", "    doc.zones[0].air_speed_m_s = 0.35;\n    doc.zones[0].local_air_temperature_c = Some(24.5);\n    let report = check_full_environment(&doc);\n    let d = "),
     swap("part_1::draught_rate_percent(zone.t_op_summer_c, zone.air_speed_m_s", "part_1::draught_rate_percent(zone.local_air_temperature_c.unwrap_or(zone.t_op_summer_c), zone.air_speed_m_s"))
edit(LAWS / "🐍️.py", swap('draught_rate_percent(float(z.get("tOpSummerC", 24.5)),', 'draught_rate_percent(float(z["tOpSummerC"] if z.get("localAirTemperatureC") is None else z["localAirTemperatureC"]),'))
edit(ANY / "📚️examples/🧪️tests/🚦️names/🐍️.py",
     swap('        if 20.0 <= zone["t-op-summer-c"] <= 26.0:\n', '        if 20.0 <= (zone.get("local-air-temperature-c") or 0.0) <= 26.0:\n'),
     swap('RATES.draught_rate_percent(zone["t-op-summer-c"], zone["air-speed-m-s"]', 'RATES.draught_rate_percent(zone["local-air-temperature-c"], zone["air-speed-m-s"]'),
     swap('if not (20.0 <= zone["t-op-summer-c"] <= 26.0 and', 'if not (20.0 <= (zone.get("local-air-temperature-c") or 0.0) <= 26.0 and'),
     after('known = {', '"localAirTemperatureC": "local-air-temperature-c", '))
TRACE = [
    ("The local air temperature is assumed to equal the operative temperature, so a met limit stays unverified.", "Without a recorded local air temperature the rate is an estimate at the operative temperature and stays open; a met limit stays unverified until its value is confirmed in print."),
    ("Die örtliche Lufttemperatur wird der operativen Temperatur gleichgesetzt; ein eingehaltener Grenzwert bleibt daher ungeprüft.", "Ohne erfasste örtliche Lufttemperatur ist die Rate eine Schätzung mit der operativen Temperatur und bleibt offen; ein eingehaltener Grenzwert bleibt ungeprüft, bis sein Wert im Druck bestätigt ist."),
]
for name in ("🔣️.json", "🦀️.rs"):
    edit(ANY / "🧭️spec-trace" / name, *(swap(old, new) for old, new in TRACE))
edit(ANY / "🧪️tests/🚦️check-outcome-din16798-1/🥒️.feature", swap("and the draught rate assumes the local air temperature.", "and the draught rate is only an estimate while the local air temperature is not recorded."))
# endregion ⚖️Checks
if sys.argv[1] == "--go":
    for path, text in STAGED.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
print(f"{len(STAGED)} files {'written' if sys.argv[1] == '--go' else 'ready, nothing written'}")
