import { mkdtempSync, readFileSync, readdirSync, rmSync, mkdirSync, cpSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
const root = process.argv[2]!, outDir = process.argv[3]!;
const S = root + "/🎓️teaching/🏛️architecture/🧍️staffage";
const { exportCast } = await import(S + "/🔨️modules/📤️export/🎭️cast/🟦️.ts");
const manifest = JSON.parse(readFileSync(S + "/🧫️fixtures/🎭️cast-export/🔣️.json", "utf8")).manifest;
const pinned = JSON.parse(readFileSync(S + "/🧫️fixtures/🚀️export-performance/🔣️.json", "utf8")).castDigests;
rmSync(outDir, { recursive: true, force: true }); mkdirSync(outDir, { recursive: true });
await exportCast(manifest, Object.keys(pinned), outDir);
const ei = (svg: string) => svg.replace(/"revision": "sha256:[0-9a-f]{64}"/gu, '"revision": "sha256:0"').replace(/data-value="([^"]*)"/gu, (_, v) => `data-value="${Number(Number(v).toPrecision(4))}"`);
for (const [cast, p] of Object.entries(pinned) as any) {
  const files = readdirSync(join(outDir, cast)).sort();
  const bad = files.filter((f) => createHash("sha256").update(ei(readFileSync(join(outDir, cast, f), "utf8"))).digest("hex") !== p.sha256[f]);
  console.log(cast, files.length, "mismatch", bad.length, bad.slice(0, 20).join(" "), "missing", Object.keys(p.sha256).filter((f) => !files.includes(f)).join(" "));
}
