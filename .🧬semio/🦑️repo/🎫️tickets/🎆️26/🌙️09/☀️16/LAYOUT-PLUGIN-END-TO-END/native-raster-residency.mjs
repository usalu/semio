import { createReadStream } from "node:fs";
import { createInterface } from "node:readline";
import { pathToFileURL } from "node:url";

const marker = "[TRACE] renderer raster-residency ";
const integer = /^[0-9]+$/u;
const digest = /^[0-9a-f]{64}$/u;

export function createRasterResidencySummary() {
  const groups = new Map();
  return {
    accept(line) {
      const start = line.indexOf(marker);
      if (start < 0) return;
      const fields = Object.fromEntries(line.slice(start + marker.length).split(/\s+/u).filter((part) => part.includes("=")).map((part) => part.split("=", 2)));
      const { stage, scene, preview, operation, key, count } = fields;
      if (!["committed", "pruned"].includes(stage) || ![scene, preview, operation].every((value) => integer.test(value))) return;
      if (key === undefined ? !integer.test(count) || !Number.isSafeInteger(Number(count)) : count !== undefined || !digest.test(key)) return;
      const id = [scene, preview, operation].join("/");
      const group = groups.get(id) ?? { scene, preview, operation };
      const observation = group[stage] ?? { keys: new Set(), count: undefined, invalid: false };
      if (observation.count !== undefined) observation.invalid = true;
      if (key === undefined) observation.count = Number(count);
      else if (observation.keys.has(key)) observation.invalid = true;
      else observation.keys.add(key);
      group[stage] = observation;
      groups.set(id, group);
    },
    summary() {
      const complete = (observation) => observation && !observation.invalid && observation.count === observation.keys.size;
      const rows = [];
      for (const { scene, preview, operation, committed, pruned } of groups.values()) {
        if (!complete(committed) || !complete(pruned) || [...pruned.keys].some((key) => !committed.keys.has(key))) continue;
        rows.push({ scene, preview, operation, retained: [...pruned.keys].sort(), retired: [...committed.keys].filter((key) => !pruned.keys.has(key)).sort() });
      }
      return rows;
    },
  };
}

export function summarizeRasterResidency(lines) {
  const observations = createRasterResidencySummary();
  for (const line of lines) observations.accept(line);
  return observations.summary();
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  if (process.argv.length !== 3) throw Error("Usage: native-raster-residency.mjs <captured diagnostic log>");
  const observations = createRasterResidencySummary();
  for await (const line of createInterface({ input: createReadStream(process.argv[2]), crlfDelay: Infinity })) observations.accept(line);
  const rows = observations.summary();
  console.log(JSON.stringify(rows, null, 2));
  if (!rows.length) process.exitCode = 1;
}
