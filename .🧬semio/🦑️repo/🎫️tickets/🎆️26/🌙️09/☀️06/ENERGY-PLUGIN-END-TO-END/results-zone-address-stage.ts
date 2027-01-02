import { readFile, writeFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { createRustSourceAnalysisV1, readRustSourceClosureV1, rustSourceCountsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

export const paths = ["✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🧪️tests/🔬️unit/🦀️.rs","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🧪️tests/🧫️fixtures/zone-address.json","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️results/🧪️tests/🧫️fixtures/zone-address.schema.json"];
export const fixture = [
  {
    "section": "hourly",
    "zones": 2,
    "requested": 0,
    "expected": "building"
  },
  {
    "section": "duration",
    "zones": 2,
    "requested": 0,
    "expected": "building"
  },
  {
    "section": "hourly",
    "zones": 2,
    "requested": 2,
    "expected": "zone-2"
  },
  {
    "section": "balance",
    "zones": 2,
    "requested": 0,
    "expected": "zone-1"
  },
  {
    "section": "balance",
    "zones": 2,
    "requested": 2,
    "expected": "zone-2"
  },
  {
    "section": "hourly",
    "zones": 2,
    "requested": 3,
    "expected": "missing"
  },
  {
    "section": "duration",
    "zones": 2,
    "requested": 4294967295,
    "expected": "missing"
  },
  {
    "section": "balance",
    "zones": 2,
    "requested": 3,
    "expected": "missing"
  },
  {
    "section": "balance",
    "zones": 0,
    "requested": 0,
    "expected": "empty"
  },
  {
    "section": "hourly",
    "zones": 0,
    "requested": 0,
    "expected": "building"
  },
  {
    "section": "hourly",
    "zones": 128,
    "requested": 128,
    "expected": "zone-128"
  },
  {
    "section": "duration",
    "zones": 128,
    "requested": 129,
    "expected": "missing"
  }
];
export const schema = {
  "type": "array",
  "minItems": 1,
  "items": {
    "type": "object",
    "additionalProperties": false,
    "required": [
      "section",
      "zones",
      "requested",
      "expected"
    ],
    "properties": {
      "section": {
        "enum": [
          "hourly",
          "duration",
          "balance"
        ]
      },
      "zones": {
        "type": "integer",
        "minimum": 0,
        "maximum": 128
      },
      "requested": {
        "type": "integer",
        "minimum": 0,
        "maximum": 4294967295
      },
      "expected": {
        "type": "string",
        "pattern": "^(building|missing|empty|zone-[1-9][0-9]*)$"
      }
    }
  }
};

export function scopeZoneSource(source: string): string {
  const change = (prior: string, next: string) => {
    const at = source.indexOf(prior);
    if (at < 0 || source.indexOf(prior, at + prior.length) >= 0) throw new Error("Results source anchor changed: " + prior.split("\n")[0]);
    source = source.slice(0, at) + next + source.slice(at + prior.length);
  };
  change("    chart: Option<BuiltNode>,\n    table: Option<Table>,\n}", "    chart: Option<BuiltNode>,\n    table: Option<Table>,\n    notice: Option<&'static str>,\n}");
  change("let mut body = Body { controls: Vec::new(), chart: None, table: None };", "let mut body = Body { controls: Vec::new(), chart: None, table: None, notice: None };");
  change(".enumerate().take(ui::UI_FIXED_LIST_ITEMS - 1).map(|(index, zone)|", ".enumerate().map(|(index, zone)|");
  change("if figures.zones.len() < ui::UI_FIXED_LIST_ITEMS - 1 {", "let unavailable = value as usize > figures.zones.len();\n        if figures.zones.len() + building as usize + unavailable as usize <= ui::UI_FIXED_LIST_ITEMS {");
  change("body.controls.push(select(\"zone\", say(locale, \"Zone\", \"Zone\"), &value.to_string(), &zone_options(building))?);", "let text = value.to_string();\n            let mut options = zone_options(building);\n            if unavailable { options.insert(0, (text.clone(), format!(\"{} {value}\", say(locale, \"Unavailable zone\", \"Zone nicht verfügbar\")))); }\n            body.controls.push(select(\"zone\", say(locale, \"Zone\", \"Zone\"), &text, &options)?);");
  change("            body.controls.push(input(\"zone\", say(locale, \"Zone number (0 = building)\", \"Zonennummer (0 = Gebäude)\"), &value.to_string(), InputKind::Number)?);", "            let label = if building { say(locale, \"Zone number (0 = building)\", \"Zonennummer (0 = Gebäude)\") } else { say(locale, \"Zone number\", \"Zonennummer\") };\n            body.controls.push(input(\"zone\", label, &value.to_string(), InputKind::Number)?);");
  change("    match section {\n        Section::Summary => body.table", "    let zone = if matches!(section, Section::Hourly | Section::Duration | Section::Balance) {\n        let building = !matches!(section, Section::Balance);\n        if !building && figures.zones.is_empty() {\n            body.notice = Some(say(locale, \"This run has no zone results.\", \"Dieser Lauf enthält keine Zonenergebnisse.\"));\n            return Ok(body);\n        }\n        let value = if building { view.zone } else { view.zone.max(1) };\n        zone_control(&mut body, building, value)?;\n        let zone = (value as usize).checked_sub(1);\n        if zone.is_some_and(|index| index >= figures.zones.len()) {\n            body.notice = Some(say(locale, \"This zone number is outside the results. Choose a zone from this run.\", \"Diese Zonennummer liegt außerhalb der Ergebnisse. Wählen Sie eine Zone dieses Laufs.\"));\n            return Ok(body);\n        }\n        zone\n    } else {\n        None\n    };\n    match section {\n        Section::Summary => body.table");
  change("            zone_control(&mut body, true, view.zone)?;\n            let zone = (view.zone as usize).checked_sub(1).filter(|zone| *zone < figures.zones.len());\n", "");
  change("        Section::Balance => {\n            let index = (view.zone as usize).saturating_sub(1).min(figures.zones.len().saturating_sub(1));\n            zone_control(&mut body, false, index as u32 + 1)?;\n            body.table = figures.zones.get(index).map(|zone| report::balance_table(figures, zone, measure));\n        }", "        Section::Balance => body.table = zone.and_then(|index| figures.zones.get(index)).map(|zone| report::balance_table(figures, zone, measure)),");
  change("    children.extend(shown.chart);", "    if let Some(notice) = shown.notice { children.push(line(\"zone-notice\", notice)?); }\n    children.extend(shown.chart);");
  return source;
}

export const rustLaw = "\n#[test]\nfn zone_results_keep_the_requested_scope_or_explain_why_unavailable() {\n    use crate::results::ledger::{Ledger, LedgerPlan, Period, Quantity, SeriesSpec, ZoneHour, ZoneSpec};\n    let law: serde_json::Value = serde_json::from_str(include_str!(\"../🧫️fixtures/zone-address.json\")).unwrap();\n    for row in law.as_array().unwrap() {\n        let count = row[\"zones\"].as_u64().unwrap() as u16;\n        let requested = row[\"requested\"].as_u64().unwrap() as u32;\n        let section = Section::from_id(row[\"section\"].as_str().unwrap());\n        let zones = (1..=count).map(|zone| ZoneSpec { id: u32::from(zone), name: format!(\"Zone {zone}\"), floor_area_m2: 1.0, multiplier: 1, counts_floor_area: true, ideal: true }).collect();\n        let series = (0..count).map(|zone| SeriesSpec { quantity: Quantity::AirTemperature, zone: Some(zone), period: Period::Hour }).collect();\n        let plan = LedgerPlan { sizing: None, faces: 0, zones, series, ignored_outputs: Vec::new(), approximations: Vec::new(),\n            location: String::new(), synthetic_weather: true, start: (2027, 1, 1), hours: 1 };\n        let mut ledger = Ledger::admit(&plan).unwrap();\n        ledger.begin_hour(1, 0.0);\n        for zone in 0..count {\n            ledger.record_zone(usize::from(zone), ZoneHour { air_temperature_c: 20.0 + f64::from(zone), radiant_temperature_c: 20.0, ..ZoneHour::default() });\n        }\n        ledger.end_hour();\n        let source = ledger.bytes();\n        let figures = LedgerFigures::read(&source).unwrap();\n        let view = ResultsViewState { zone: requested, ..ResultsViewState::default() };\n        for locale in [Locale::En, Locale::De] {\n            let shown = body(section, &figures, &source, &view, Measure { system: crate::editor_config::display_units::UnitSystem::Si, locale }).unwrap();\n            let expected = row[\"expected\"].as_str().unwrap();\n            if expected == \"missing\" || expected == \"empty\" {\n                assert!(shown.table.is_none() && shown.chart.is_none());\n                let message = if expected == \"missing\" {\n                    say(locale, \"This zone number is outside the results. Choose a zone from this run.\", \"Diese Zonennummer liegt außerhalb der Ergebnisse. Wählen Sie eine Zone dieses Laufs.\")\n                } else {\n                    say(locale, \"This run has no zone results.\", \"Dieser Lauf enthält keine Zonenergebnisse.\")\n                };\n                assert_eq!(shown.notice, Some(message));\n                continue;\n            }\n            assert!(shown.notice.is_none());\n            let table = shown.table.expect(\"available selection\");\n            if let Some(zone) = expected.strip_prefix(\"zone-\") {\n                if matches!(section, Section::Balance) { assert!(table.title.ends_with(&format!(\"Zone {zone}\"))); }\n                else {\n                    let temperature = 19 + zone.parse::<u16>().unwrap();\n                    assert_eq!(table.rows[0][1], format!(\"{temperature}{}00\", say(locale, \".\", \",\")));\n                }\n            } else {\n                assert!(table.title.starts_with(say(locale, \"Heating load\", \"Heizlast\")));\n            }\n        }\n    }\n}\n";

async function verify() {
  const [owner, tests, law, schemaFile] = paths;
  const before = await Promise.all([readFile(owner, "utf8"), readFile(tests, "utf8")]);
  const overlay = new Map([
    [owner, scopeZoneSource(before[0])],
    [tests, before[1].trimEnd() + "\n" + rustLaw],
    [law, JSON.stringify(fixture, null, 2) + "\n"],
    [schemaFile, JSON.stringify(schema, null, 2) + "\n"],
  ]);
  const root = resolve(".");
  for (const path of overlay.keys()) {
    if (resolve(path).length > 256) throw new Error("Path limit: " + path);
  }
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
  for (const path of [owner, tests]) {
    const tree = parser.parse(overlay.get(path)!);
    if (tree.rootNode.hasError()) throw new Error("Rust grammar at " + path);
    tree.delete();
  }
  parser.delete();
  const cfg = ["target_arch=aarch64", "target_os=macos", "target_family=unix", "target_vendor=apple", "unix", "target_pointer_width=64", "target_endian=little", "panic=abort", "test", "debug_assertions", ..."8 16 32 64 ptr".split(" ").map(x => "target_has_atomic=" + x)];
  const inputs = await readRustSourceClosureV1([resolve(owner)], root, cfg, async path => {
    const proposed = overlay.get(relative(root, path));
    if (proposed !== undefined) return Buffer.from(proposed);
    try { return await readFile(path); } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  }, {manifestDirectory: resolve(dirname(owner), "📦️packages/🦀️rust"), generated(){}, compilerGenerated(){}}, createRustSourceAnalysisV1(), false);
  const counts = rustSourceCountsV1(inputs);
  console.log(counts);
  if (counts.bytes > 262144 || counts.lines > 4000 || counts.files > 32) throw new Error("Results native test source cap");
  if (process.argv.includes("--mount")) {
    if (await readFile(owner, "utf8") !== before[0] || await readFile(tests, "utf8") !== before[1]) throw new Error("Results source drift");
    for (const [path, body] of overlay) await writeFile(path, body);
    for (const [path, body] of overlay) if (await readFile(path, "utf8") !== body) throw new Error("Results mount drift at " + path);
  }
}

if (import.meta.main) await verify();
