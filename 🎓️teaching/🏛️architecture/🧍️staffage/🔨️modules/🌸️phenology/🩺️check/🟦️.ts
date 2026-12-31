/** 🩺️ Habitat check CLI: validates the habitat files against the schema and the semantic rules and runs every observation through the phenology engine.
 *
 * `repo tools exec bun -- <this file> [--asset <id>[,<id>]] [--stations <climate json>] [--quiet]`
 *
 * Exit code 1 when a file fails. A plant without a habitat file is listed as missing.
 *
 * @see ../🟦️.ts — the engine
 * @see ../../../🧬️schema/🌱️habitat/🔣️.json — the contract
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import Ajv from "ajv";
import type { LonLat, Station } from "../../../🧬️schema/🌍️climate/🟦️.ts";
import type { Habitat, HabitatDocument } from "../../../🧬️schema/🌱️habitat/🟦️.ts";
import type { Text } from "../../../🧬️schema/🟦️.ts";
import { dailyClimate } from "../../🌍️climate/🟦️.ts";
import { beginOf, inWindow, yearOf } from "../🟦️.ts";
import { suitabilityOf } from "../🌍️suitability/🟦️.ts";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");
const VEGETATION = join(ROOT, "🗂️catalog/🌳️vegetation");
const read = (path: string): any => JSON.parse(readFileSync(path, "utf8"));

/** ✅️ The schema validator of habitat documents. */
export function habitatValidator(): (document: unknown) => string[] {
  const ajv = new Ajv({ allErrors: true, strict: false });
  ajv.addSchema(read(join(ROOT, "🧬️schema/🔣️.json")));
  const validate = ajv.compile(read(join(ROOT, "🧬️schema/🌱️habitat/🔣️.json")));
  return (document) => (validate(document) ? [] : (validate.errors ?? []).slice(0, 12).map((error) => `schema ${error.instancePath || "/"} ${error.message}${error.params && "additionalProperty" in error.params ? ` (${(error.params as { additionalProperty: string }).additionalProperty})` : ""}`));
}

const crosses = (a: LonLat, b: LonLat, c: LonLat, d: LonLat): boolean => {
  const side = (p: LonLat, q: LonLat, r: LonLat): number => Math.sign((q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]));
  return side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
};

/** 🔺️ Whether a ring is simple: no repeated point and no two edges crossing. */
export function isSimpleRing(ring: readonly LonLat[]): boolean {
  if (ring.length < 3 || new Set(ring.map((point) => point.join())).size !== ring.length) return false;
  const n = ring.length;
  for (let i = 0; i < n; i++)
    for (let j = i + 2; j < n; j++) if ((i > 0 || j < n - 1) && crosses(ring[i]!, ring[(i + 1) % n]!, ring[j]!, ring[(j + 1) % n]!)) return false;
  return true;
}

/** 🧭️ Whether a dot path names a value of the habitat: keys of objects, and the id of an entry of a list. */
export function hasPath(habitat: Habitat, path: string): boolean {
  const step = (value: unknown, key: string): unknown =>
    Array.isArray(value) ? value.find((entry) => (entry as { id?: string }).id === key) : typeof value === "object" && value !== null && Object.hasOwn(value, key) ? (value as Record<string, unknown>)[key] : undefined;
  return path.split(".").reduce<unknown>(step, habitat) !== undefined;
}

/** 🧐️ The rules the schema cannot state. */
export function habitatIssues(habitat: Habitat, asset: string, stations: ReadonlyMap<string, Station>): string[] {
  const issues: string[] = [];
  const unique = (what: string, ids: readonly string[]): void => {
    for (const id of new Set(ids.filter((id, i) => ids.indexOf(id) !== i))) issues.push(`${what} id "${id}" is not unique`);
  };
  const stages = new Set(habitat.calendar.map((stage) => stage.id));
  const references = new Set(habitat.references.map((reference) => reference.id));
  const text = (where: string, value: Text, translated: boolean): void => {
    if (!value.en.trim() || !value.de.trim()) issues.push(`${where}: a language is empty`);
    else if (translated && value.en === value.de) issues.push(`${where}: en and de are the same`);
  };
  if (habitat.asset !== asset) issues.push(`asset "${habitat.asset}" is not the folder "${asset}"`);
  for (const path of habitat.estimates) if (!hasPath(habitat, path)) issues.push(`estimate "${path}" names no value`);
  unique("region", habitat.regions.map((region) => region.id));
  unique("planting", habitat.planting.map((way) => way.id));
  unique("stage", habitat.calendar.map((stage) => stage.id));
  unique("reference", habitat.references.map((reference) => reference.id));
  text("origin", habitat.origin, true);
  text("site.soil", habitat.site.soil, habitat.site.soil.en.length > 20);
  text("site.notes", habitat.site.notes, true);
  for (const [name, [low, high]] of [["climate.warmestMonthC", habitat.climate.warmestMonthC], ["climate.precipitationMm", habitat.climate.precipitationMm], ["site.ph", habitat.site.ph], ["site.elevationM", habitat.site.elevationM]] as const)
    if (low > high) issues.push(`${name}: ${low} exceeds ${high}`);
  for (const region of habitat.regions) {
    text(`region ${region.id}`, region.title, false);
    if (!isSimpleRing(region.ring)) issues.push(`region ${region.id}: the ring is not simple`);
    if (region.ring.some(([lon, lat]) => Math.abs(lon) > 180 || Math.abs(lat) > 85)) issues.push(`region ${region.id}: a point leaves |lon| 180 / |lat| 85`);
    if (region.ring.some(([lon], i) => Math.abs(lon - region.ring[(i + 1) % region.ring.length]![0]) > 180)) issues.push(`region ${region.id}: an edge crosses the 180° meridian`);
  }
  for (const way of habitat.planting) {
    text(`planting ${way.id}`, way.title, false);
    if (way.meanC[0] > way.meanC[1]) issues.push(`planting ${way.id}: meanC is reversed`);
    for (const stage of way.stages ?? []) if (!stages.has(stage)) issues.push(`planting ${way.id}: unknown stage "${stage}"`);
  }
  for (const stage of habitat.calendar) {
    text(`stage ${stage.id}`, stage.title, false);
    text(`stage ${stage.id} description`, stage.description, true);
    for (const trigger of [...stage.all, ...(stage.latest ?? [])]) if ("since" in trigger && !stages.has(trigger.since)) issues.push(`stage ${stage.id}: trigger since unknown stage "${trigger.since}"`);
  }
  if (!stages.has(habitat.authored)) issues.push(`authored stage "${habitat.authored}" does not exist`);
  if (!stages.has(habitat.steady)) issues.push(`steady stage "${habitat.steady}" does not exist`);
  for (const observation of habitat.observations) {
    if (!stages.has(observation.stage)) issues.push(`observation: unknown stage "${observation.stage}"`);
    if (!references.has(observation.reference)) issues.push(`observation ${observation.stage}: unknown reference "${observation.reference}"`);
    if (!stations.has(observation.station)) issues.push(`observation ${observation.stage}: unknown station "${observation.station}"`);
  }
  return issues;
}

/** 🔭️ An observation judged against the simulated year of its station. */
export type Outcome = { readonly station: string; readonly stage: string; readonly from: number; readonly to: number; readonly begin: number | undefined; readonly ok: boolean; readonly note: string };

/** 🔭️ Runs every observation with a known station and stage through the engine under normal weather. */
export function observe(habitat: Habitat, stations: ReadonlyMap<string, Station>): Outcome[] {
  const years = new Map<string, ReturnType<typeof yearOf>>();
  return habitat.observations.flatMap((observation) => {
    const station = stations.get(observation.station);
    if (!station || !habitat.calendar.some((stage) => stage.id === observation.stage)) return [];
    let year = years.get(station.id);
    if (!year) years.set(station.id, (year = yearOf(habitat, dailyClimate(station.normals), station.at[1])));
    const begin = beginOf(year, observation.stage);
    const note = year.stuck ? `stuck in ${year.stuck.stage} at ${JSON.stringify(year.stuck.trigger)}` : begin === undefined ? `never begins; year: ${year.stages.map((span) => `${span.id} ${span.from}-${span.to}`).join(", ")}` : "";
    return [{ station: station.id, stage: observation.stage, from: observation.from, to: observation.to, begin, ok: begin !== undefined && inWindow(begin, observation.from, observation.to), note }];
  });
}

const dateOf = (day: number): string => new Date(Date.UTC(2026, 0, day)).toISOString().slice(5, 10);

function main(): number {
  const { values } = parseArgs({ options: { asset: { type: "string", multiple: true }, stations: { type: "string" }, quiet: { type: "boolean" } } });
  const stations = new Map<string, Station>((read(values.stations ?? join(ROOT, "🗂️catalog/🌍️climate/🔣️.json")).stations as Station[]).map((station) => [station.id, station]));
  const schema = habitatValidator();
  const assets = values.asset?.flatMap((value) => value.split(",")) ?? readdirSync(VEGETATION, { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => entry.name).sort();
  const failed: string[] = [];
  const missing: string[] = [];
  const warned: string[] = [];
  for (const asset of assets) {
    const file = join(VEGETATION, asset, "🌱️habitat/🔣️.json");
    if (!existsSync(file)) {
      missing.push(asset);
      continue;
    }
    let issues: string[] = [];
    let outcomes: Outcome[] = [];
    let extra = "";
    let unobserved = false;
    try {
      const document = read(file) as HabitatDocument;
      issues = schema(document);
      if (issues.length === 0) {
        const habitat = document.habitat;
        unobserved = habitat.observations.length === 0;
        issues = habitatIssues(habitat, asset, stations);
        outcomes = observe(habitat, stations);
        extra = [...new Set(habitat.observations.map((o) => o.station))]
          .flatMap((id) => {
            const station = stations.get(id);
            if (!station) return [];
            const place = { longitude: station.at[0], latitude: station.at[1], elevationM: station.elevationM };
            const judged = suitabilityOf(habitat, station.normals, dailyClimate(station.normals), { anomalyK: 0, rainShare: 1, irrigated: false, shelter: "open" }, place);
            return [`${id} ${judged.verdict} ${judged.hardinessZone}${judged.reasons.length ? ` (${judged.reasons.map((r) => `${r.code} ${Math.round(r.value)}/${r.limit}`).join(", ")})` : ""}`];
          })
          .join("; ");
      }
    } catch (error) {
      issues.push((error as Error).message);
    }
    const ok = issues.length === 0 && outcomes.every((outcome) => outcome.ok);
    if (!ok) failed.push(asset);
    if (unobserved) warned.push(asset);
    if (ok && !unobserved && values.quiet) continue;
    console.log(`${ok ? "✓" : "✗"} ${asset}`);
    if (unobserved) console.log("    warning: no observations, the calendar is unchecked");
    for (const issue of issues) console.log(`    ${issue}`);
    for (const o of outcomes) console.log(`    ${o.ok ? "ok  " : "FAIL"} ${o.station} ${o.stage}: begins ${o.begin === undefined ? "never" : `${o.begin} (${dateOf(o.begin)})`}, allowed ${o.from}-${o.to} (${dateOf(o.from)}..${dateOf(o.to)})${o.note ? ` — ${o.note}` : ""}`);
    if (extra) console.log(`    verdicts: ${extra}`);
  }
  console.log(`${assets.length} plants: ${assets.length - failed.length - missing.length} pass, ${failed.length} fail, ${missing.length} without habitat file`);
  if (failed.length) console.log(`failed: ${failed.join(", ")}`);
  if (warned.length) console.log(`warnings (no observations): ${warned.join(", ")}`);
  if (missing.length) console.log(`missing: ${missing.join(", ")}`);
  return failed.length > 0 || (values.asset !== undefined && missing.length > 0) ? 1 : 0;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exitCode = main();
