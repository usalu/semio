/** 📦️ Really exports one clip of an asset (model JSON plus one FBX per view at scale 1:100) through the batch exporter and prints files, sizes and time as JSON: bun export.ts <asset> <clip> <out dir> [views, comma separated] */
import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { type BatchManifest, exportModels } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🟦️.ts";
const [id, clip, out, views] = process.argv.slice(2);
const started = performance.now();
await exportModels({ style: "realistic", out: out!, assets: [id!], views: (views ?? "light-solid,thermal,forces").split(",") as never, scales: [100], clips: [clip!], poses: [], force: true });
const manifest = JSON.parse(readFileSync(join(out!, "manifest.json"), "utf8")) as BatchManifest;
console.log(JSON.stringify({ asset: id, clip, seconds: Math.round((performance.now() - started) / 1000), rssMB: Math.round(process.memoryUsage().rss / 1e6), files: manifest.files.filter((f) => f.kind !== "zip").map((f) => ({ file: f.file.split("/").pop(), bytes: f.bytes })) }));
void statSync;
process.exit(0);
