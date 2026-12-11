import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { spawnSync } from "node:child_process";
import Ajv from "ajv";
import Decimal from "decimal.js";

const [root, fixture, generated, rustc] = process.argv.slice(2);
const read = path => readFileSync(join(root, path), "utf8");
const { month, days, horizontalIrradianceWM2, grossAreaM2, gValue, shadingFactor, cases } = JSON.parse(readFileSync(fixture, "utf8"));
const ratioKnown = ratio => ratio !== null && ratio >= 0 && ratio <= 1;
for (const row of cases) {
  const ratio = ratioKnown(row.ratio) ? row.ratio : 1;
  const gain = new Decimal(grossAreaM2).mul(ratio).mul(horizontalIrradianceWM2).mul(gValue).mul(shadingFactor).mul(24).mul(days).div(1000);
  assert(gain.eq(row.gainKwh), row.name);
  assert.equal(!ratioKnown(row.ratio), row.unverified, row.name);
}

registerHooks({resolve(specifier, context, next) {
  if (specifier === "@semio-tech/norm-js/registry/contract") {
    return {url: pathToFileURL(resolve("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🟦️.ts")).href, shortCircuit: true};
  }
  return next(specifier, context);
}});
const mutation = "🧬️schema/🧬️mutations";
const diff = "🧬️schema/🔺️diff";
const {parseDin18599Mutation} = await import(pathToFileURL(resolve(root, mutation, "🟦️.ts")).href);
const {parseDin18599ElementsPatch} = await import(pathToFileURL(resolve(root, diff, "🟦️.ts")).href);
const leaf = JSON.parse(read(mutation + "/🔅change-element-transparent-area-ratio/🧬️schema/🔣️.json"));
const validate = new Ajv({strict: false}).compile(leaf);
const patch = {labelEn: null, labelDe: null, kind: null, zoneId: null, areaM2: null, uValueWM2k: null, orientationDeg: null, tiltDeg: null, gValue: null, fc: null, transparentAreaRatio: null, adjacency: null};
assert.deepEqual(parseDin18599ElementsPatch(patch), patch);
for (const row of cases) {
  const value = row.ratio;
  const operation = {mutation: "changeElementTransparentAreaRatio", elementId: "win-s", newTransparentAreaRatio: value};
  const modified = {...patch, transparentAreaRatio: {value}};
  if (value === null || ratioKnown(value)) {
    assert(validate(operation), row.name);
    assert.deepEqual(parseDin18599Mutation(operation), operation, row.name);
    assert.deepEqual(parseDin18599ElementsPatch(modified), modified, row.name);
  } else {
    assert(!validate(operation), row.name);
    assert.throws(() => parseDin18599Mutation(operation), row.name);
    assert.throws(() => parseDin18599ElementsPatch(modified), row.name);
  }
}

function extract(text, start, end) {
  const first = text.indexOf(start);
  const last = text.indexOf(end, first + start.length);
  assert(first >= 0 && last >= 0, start);
  return text.slice(first, last);
}
const checks = "🧬️schema/💡️inferences/⚖️checks/";
const model = read("🧬️schema/📸️snapshot/🦀️.rs");
const balance = read(checks + "🧮️balance-model/🦀️.rs");
const potsdam = read(checks + "☀️potsdam-irradiance/🦀️.rs");
const report = read(checks + "🩺️document-evaluation/🦀️.rs");
const float = value => String(value).match(/[.e]/) ? String(value) : value + ".0";
const parts = [
  "struct ElementKind(bool); impl ElementKind { fn transmits_solar_radiation(&self) -> bool { self.0 } }",
  "struct EnvelopeElement { kind: ElementKind, area_m2: f64, orientation_deg: f64, tilt_deg: f64, g_value: f64, fc: f64, transparent_area_ratio: Option<f64> }",
  "struct MonthlyClimate { g_h_w_m2: [f64;12] }",
  "struct Din18599Snapshot { elements: Vec<EnvelopeElement> }",
  "const DIN_V_18599_1_DAYS_PER_MONTH: [f64;12] = [31.,28.,31.,30.,31.,30.,31.,31.,30.,31.,30.,31.];",
  extract(model, "impl EnvelopeElement {", "/// 🔥 Heating system"),
  model.match(/^pub const POTSDAM_HORIZONTAL_IRRADIANCE_W_M2:.*$/m)[0],
  potsdam.replace(/^\/\/![^\n]*\n/gm, "").replace(/^use semio_s_artifact_norm_din18599_model::POTSDAM_HORIZONTAL_IRRADIANCE_W_M2;$/m, ""),
  extract(balance, "fn solar_irradiance_for_element(", "/// 🧱 Effective heat storage").replace("pub fn solar_gains_month_kwh", "fn solar_gains_month_kwh"),
  extract(report, "fn missing_transparent_area_basis(", "/// ☀️ Discloses"),
  "fn main() {",
  ...cases.map(({ratio, gainKwh, unverified, name}) => [
    "{ let document = Din18599Snapshot { elements: vec![EnvelopeElement { kind: ElementKind(true), area_m2: ",
    float(grossAreaM2), ", orientation_deg: 180.0, tilt_deg: 0.0, g_value: ", float(gValue), ", fc: ", float(shadingFactor),
    ", transparent_area_ratio: ", ratio === null ? "None" : "Some(" + float(ratio) + ")", " }] };",
    "let climate = MonthlyClimate { g_h_w_m2: [" + float(horizontalIrradianceWM2) + ";12] };",
    "assert!((solar_gains_month_kwh(&document,&climate," + month + ")-" + float(gainKwh) + ").abs()<1e-10," + JSON.stringify(name) + ");",
    "assert_eq!(missing_transparent_area_basis(&document)," + unverified + "," + JSON.stringify(name) + "); }",
  ].join("")),
  "}",
];
mkdirSync(generated, {recursive: true});
const probe = join(generated, "din18599-authored-solar-ratio.rs");
const binary = join(generated, "din18599-authored-solar-ratio");
writeFileSync(probe, parts.join("\n"));
for (const [command, arguments_] of [[rustc, ["--edition", "2024", "-o", binary, probe]], [binary, []]]) {
  const result = spawnSync(command, arguments_, {stdio: "inherit"});
  if (result.error) throw result.error;
  assert.equal(result.status, 0);
}
console.log("Production Rust gain and basis predicates, decimal.js, and TypeScript/Ajv wires agree on " + cases.length + " cases.");

