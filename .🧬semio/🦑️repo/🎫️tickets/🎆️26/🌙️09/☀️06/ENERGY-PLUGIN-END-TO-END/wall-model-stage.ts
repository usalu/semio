import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createTwoFilesPatch } from "diff";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const pin = JSON.parse(readFileSync(join(ticket, "wall-model-pin.json"), "utf8")) as { version: number; files: { path: string; sha256: string }[] };
const digest = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function replace(text: string, before: string, after: string, count = 1): string {
  const found = text.split(before).length - 1;
  if (found !== count) throw Error(`expected ${count} matches, found ${found}: ${before.slice(0, 100)}`);
  return text.replaceAll(before, after);
}
function enumJson(text: string, count: number): string {
  let found = 0;
  const result = text.replace(/^([ \t]*)"WindAndStack"(\r?\n)([ \t]*)\]/gm, (_all, indent, nl, close) => {
    found++;
    return `${indent}"WindAndStack",${nl}${indent}"PerExteriorWallArea"${nl}${close}]`;
  });
  if (found !== count) throw Error(`enum count ${found}, expected ${count}`);
  return result;
}
function optionJson(text: string): string {
  const old = '          "WindAndStack": {\n            "en": "Wind and stack",\n            "de": "Wind und thermischer Auftrieb"\n          }';
  const next = old + ',\n          "PerExteriorWallArea": {\n            "en": "Per exterior wall area",\n            "de": "Pro Außenwandfläche"\n          }';
  return replace(text, old, next);
}
function magnitudeLabel(text: string): string {
  return replace(replace(text, '"en": "Flow per exterior area"', '"en": "Flow per exterior surface or wall area"'), '"de": "Volumenstrom pro Außenfläche"', '"de": "Volumenstrom pro Außen- oder Außenwandfläche"');
}

export function buildWallModelOverlay(): Map<string, { before: string; after: string }> {
  if (pin.version !== 1 || pin.files.length !== 14) throw Error("pin inventory");
  const out = new Map<string, { before: string; after: string }>();
  for (const item of pin.files) {
    const before = readFileSync(resolve(root, item.path), "utf8");
    if (digest(before) !== item.sha256) throw Error(`preimage changed: ${item.path}`);
    const rel = item.path.slice(base.length);
    let after = before;
    if (rel === "🧬️schema/📸️snapshot/⚡️model/🔣️.json") after = enumJson(after, 1);
    else if (rel === "🧬️schema/🔺️diff/🧊️reference/🔣️.json") after = enumJson(after, 2);
    else if (rel === "🧬️schema/🧬️mutations/💨️infiltration/💨️create/🧬️schema/🔣️.json") after = magnitudeLabel(optionJson(enumJson(after, 1)));
    else if (rel === "🧬️schema/🧬️mutations/💨️infiltration/🔬️change-method/🧬️schema/🔣️.json") after = optionJson(enumJson(after, 1));
    else if (rel === "🧬️schema/🧬️mutations/💨️infiltration/🌫️change-flow-per-exterior-area/🧬️schema/🔣️.json") after = magnitudeLabel(after);
    else if (rel === "🧬️schema/📸️snapshot/⚡️model/🟦️.ts") after = replace(after, '|"WindAndStack"', '|"WindAndStack"|"PerExteriorWallArea"');
    else if (rel === "🧬️schema/🔺️diff/🧊️reference/🟦️.ts") after = replace(after, '|"WindAndStack"', '|"WindAndStack"|"PerExteriorWallArea"');
    else if (rel === "🧬️schema/🧬️mutations/💨️infiltration/🟦️.ts") after = replace(after, ' | "WindAndStack"', ' | "WindAndStack" | "PerExteriorWallArea"', 2);
    else if (rel === "🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql") after = replace(after, "'WindAndStack'))", "'WindAndStack','PerExteriorWallArea'))");
    else if (rel === "🚪️io/🪶️sqlite/📸️snapshot/⚙️systems/🦀️.rs") {
      after = replace(after, 'InfiltrationMethod::WindAndStack=>"WindAndStack"', 'InfiltrationMethod::WindAndStack=>"WindAndStack",crate::air_exchange::InfiltrationMethod::PerExteriorWallArea=>"PerExteriorWallArea"');
      after = replace(after, '"EffectiveLeakageArea","WindAndStack"]', '"EffectiveLeakageArea","WindAndStack","PerExteriorWallArea"]');
    }
    else if (rel === "🚪️io/🪶️sqlite/📸️snapshot/⚙️systems/🟦️.ts" || rel === "🚪️io/🪶️sqlite/📸️snapshot/📏️cells/🦀️.rs") after = replace(after, '"EffectiveLeakageArea","WindAndStack"]', '"EffectiveLeakageArea","WindAndStack","PerExteriorWallArea"]');
    else if (rel === "✏️editor/📌️panels/🔍️inspection/🦀️.rs") {
      after = replace(after, 'InfiltrationMethod::WindAndStack => "windAndStack" };', 'InfiltrationMethod::WindAndStack => "windAndStack", InfiltrationMethod::PerExteriorWallArea => "perExteriorWallArea" };');
      after = replace(after, '("windAndStack", "Wind and stack", "Wind und Auftrieb")].into_iter()', '("windAndStack", "Wind and stack", "Wind und Auftrieb"), ("perExteriorWallArea", "Per exterior wall area", "Je Außenwandfläche")].into_iter()');
      after = replace(after, 'say(locale, "Flow per exterior area", "Volumenstrom je Außenfläche").to_string(), target.flow_per_exterior_area_m3_s_m2', 'if target.method == InfiltrationMethod::PerExteriorWallArea { say(locale, "Flow per exterior wall area", "Volumenstrom je Außenwandfläche") } else { say(locale, "Flow per exterior area", "Volumenstrom je Außenfläche") }.to_string(), target.flow_per_exterior_area_m3_s_m2');
    }
    else if (rel === "✏️editor/🔍️inspector/🦀️.rs") after = replace(after, '"windAndStack" => InfiltrationMethod::WindAndStack, _ =>', '"windAndStack" => InfiltrationMethod::WindAndStack, "perExteriorWallArea" => InfiltrationMethod::PerExteriorWallArea, _ =>');
    else throw Error(`unhandled ${rel}`);
    if (after === before) throw Error(`unchanged ${rel}`);
    if (rel.endsWith(".json")) JSON.parse(after);
    out.set(item.path, { before, after });
  }
  return out;
}

if (import.meta.main) {
  const overlay = buildWallModelOverlay();
  const output = join(ticket, "🗑️generated", "wall-model");
  mkdirSync(output, { recursive: true });
  const patch = [...overlay].map(([path, value]) => createTwoFilesPatch(`a/${path}`, `b/${path}`, value.before, value.after, "", "", { context: 3 })).join("");
  writeFileSync(join(output, "changes.patch"), patch);
  writeFileSync(join(output, "stage.json"), JSON.stringify({ version: 1, files: [...overlay].map(([path, v]) => ({ path, preimage: digest(v.before), postimage: digest(v.after) })) }, null, 2) + "\n");
  if (process.argv.includes("--apply")) {
    for (const [path, value] of overlay) if (digest(readFileSync(resolve(root, path))) !== digest(value.before)) throw Error(`preimage changed before apply: ${path}`);
    const written: string[] = [];
    try {
      for (const [path, value] of overlay) {
        if (digest(readFileSync(resolve(root, path))) !== digest(value.before)) throw Error(`preimage changed during apply: ${path}`);
        writeFileSync(resolve(root, path), value.after);
        written.push(path);
      }
    } catch (error) {
      for (const path of written.reverse()) {
        const value = overlay.get(path)!;
        if (digest(readFileSync(resolve(root, path))) === digest(value.after)) writeFileSync(resolve(root, path), value.before);
      }
      throw error;
    }
  }
  console.log(JSON.stringify({ files: overlay.size, patchSha256: digest(patch), applied: process.argv.includes("--apply") }));
}
