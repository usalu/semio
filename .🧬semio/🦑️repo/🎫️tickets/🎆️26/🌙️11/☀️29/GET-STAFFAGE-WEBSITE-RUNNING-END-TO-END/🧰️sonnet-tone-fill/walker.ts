/** [DEBUG] Hashes of the frames of the casts of walking-commuter exported against the scratch catalog in $GEN/catalog, as the pinned digests are made (engine independent); $GEN/hashes.json holds them. */
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const ROOT = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const gen = process.env.GEN!;
const { exportCast } = await import(`${ROOT}/🔨️modules/📤️export/🎭️cast/🟦️.ts`);
const manifest = JSON.parse(readFileSync(`${ROOT}/🧫️fixtures/🎭️cast-export/🔣️.json`, "utf8")).manifest;
const digests = JSON.parse(readFileSync(`${ROOT}/🧫️fixtures/🚀️export-performance/🔣️.json`, "utf8")).castDigests as Record<string, { sha256: Record<string, string> }>;
const engineIndependent = (svg: string): string => svg.replace(/"revision": "sha256:[0-9a-f]{64}"/gu, '"revision": "sha256:0"').replace(/data-value="([^"]*)"/gu, (_, v: string) => `data-value="${Number(Number(v).toPrecision(4))}"`);
const out = join(gen, "out");
const ids = (process.env.CASES ?? "walker-line,walker-thermal").split(",");
await exportCast(manifest, ids, out, { catalog: join(gen, "catalog") });
const hashes: Record<string, Record<string, string>> = {};
const summary: Record<string, unknown> = {};
for (const id of ids) {
  const dir = join(out, id);
  hashes[id] = {};
  const differ: string[] = [];
  let same = 0;
  for (const name of readdirSync(dir).sort()) {
    const h = createHash("sha256").update(engineIndependent(readFileSync(join(dir, name), "utf8"))).digest("hex");
    hashes[id]![name] = h;
    if (h === digests[id]!.sha256[name]) same++; else differ.push(name);
  }
  summary[id] = { files: readdirSync(dir).length, matchPinned: same, differ: differ.length };
}
writeFileSync(join(gen, "hashes.json"), JSON.stringify(hashes, null, 2));
console.log(JSON.stringify(summary));
