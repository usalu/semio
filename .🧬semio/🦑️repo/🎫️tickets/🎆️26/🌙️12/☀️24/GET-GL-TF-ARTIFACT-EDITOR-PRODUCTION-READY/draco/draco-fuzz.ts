#!/usr/bin/env repo
/** 🧨️ Hostile variants of the fixture streams: each must end in a result or a named refusal of the twin, within a time bound.
 * Any other exception marks a check the decoder is missing. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { decode, Refusal } from "./prototype.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const fixtures = JSON.parse(readFileSync(join(here, "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🐉️draco/🧪️tests/🧫️fixtures/draco.json"), "utf8"));
const streams = fixtures.cases.map((c: any) => ({ name: c.name, bytes: new Uint8Array(Buffer.from(c.draco, "base64")), ids: c.attributes.map((a: any) => a.id) }));
let state = Number(process.argv[2] ?? 1);
const random = (n: number) => (state = (state * 48271) % 2147483647) % n;

const limits = [{ faces: 1 << 12, points: 1 << 12, bytes: 1 << 22 }, { faces: 1 << 21, points: 1 << 21, bytes: 1 << 26 }];
const total = 60000;
let results = 0, refusals = 0, slowest = 0, slowestName = "";
const reasons = new Map<string, number>();
const gaps = new Map<string, string>();
for (let run = 0; run < total; run++) {
  const source = streams[run % streams.length];
  let bytes = source.bytes.slice();
  const kind = random(6);
  if (kind === 0) bytes = bytes.slice(0, random(bytes.length));
  else if (kind === 1) for (let k = 0; k <= random(3); k++) bytes[random(bytes.length)] ^= 1 << random(8);
  else if (kind === 2) for (let k = 0; k <= random(3); k++) bytes[random(bytes.length)] = [0, 1, 127, 128, 254, 255][random(6)];
  else if (kind === 3) { const at = 11 + random(Math.max(1, Math.min(40, bytes.length - 11))); for (let k = 0; k < 4 && at + k < bytes.length; k++) bytes[at + k] = random(256); }
  else if (kind === 4) { const at = random(bytes.length), other = streams[random(streams.length)].bytes, from = random(other.length), length = 1 + random(32); bytes.set(other.slice(from, from + Math.min(length, bytes.length - at)), at); }
  else { const at = 11 + random(Math.max(1, bytes.length - 11)); bytes = new Uint8Array([...bytes.slice(0, at), 255, 255, 255, 255, 15, ...bytes.slice(at + 1)]); }
  const bound = limits[(run / streams.length) & 1];
  const started = performance.now();
  try {
    decode(bytes, bound, source.ids);
    results++;
  } catch (error) {
    if (error instanceof Refusal) { refusals++; reasons.set((error as Error).message, (reasons.get((error as Error).message) ?? 0) + 1); }
    else {
      const key = `${(error as Error).message} @ ${(error as Error).stack?.split("\n").find((line) => line.includes("prototype.mjs"))?.replace(/.*prototype\.mjs:/, "line ")}`;
      if (!gaps.has(key)) gaps.set(key, `run ${run} ${source.name} kind ${kind}`);
    }
  }
  const elapsed = performance.now() - started;
  if (elapsed > slowest) { slowest = elapsed; slowestName = `run ${run} ${source.name} kind ${kind}`; }
}
console.log(`variants ${total}, results ${results}, refusals ${refusals}, unnamed ${total - results - refusals}, slowest ${slowest.toFixed(0)} ms (${slowestName})`);
console.log([...reasons].sort((a, b) => b[1] - a[1]).map(([reason, count]) => `${reason}: ${count}`).join(", "));
for (const [gap, where] of gaps) console.log("GAP", gap, "|", where);
