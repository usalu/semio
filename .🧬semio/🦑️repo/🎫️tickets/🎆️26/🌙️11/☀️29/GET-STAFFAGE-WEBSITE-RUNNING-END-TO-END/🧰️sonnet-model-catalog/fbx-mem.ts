/** Where the memory of checking one large FBX goes: bun fbx-mem.ts <asset> <clip>  exports the clip (scale 1:100, light-solid), then reads it with three in this process and with assimp in a child process, printing the peak resident MB of each step */
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { assetPathsFromFiles, readStreamedAsset } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { type BatchManifest, exportModels } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/📦️batch/🟦️.ts";
import { loadFbx } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
const [id, clip] = [process.argv[2]!, process.argv[3]!];
await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === id)!);
const mb = (n: number): number => Math.round(n / 1e6);
const dir = mkdtempSync(join(tmpdir(), "staffage-models-fbxmem-"));
try {
  let t = performance.now();
  await exportModels({ style: "realistic", out: dir, assets: [id], views: ["light-solid"], scales: [100], clips: [clip], poses: [] });
  const manifest = JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8")) as BatchManifest;
  const fbx = manifest.files.find((f) => f.kind === "fbx")!;
  console.log(`[fbx] export ${Math.round(performance.now() - t)} ms, fbx ${fbx.bytes} bytes, rss ${mb(process.memoryUsage().rss)} MB`);
  const bytes = new Uint8Array(readFileSync(join(dir, fbx.file)));
  t = performance.now();
  const root = loadFbx(bytes);
  const tracks = root.animations[0].tracks;
  console.log(`[fbx] three ${Math.round(performance.now() - t)} ms, tracks ${tracks.length}, keys ${tracks.reduce((n: number, k: { times: ArrayLike<number> }) => n + k.times.length, 0)}, rss ${mb(process.memoryUsage().rss)} MB heap ${mb(process.memoryUsage().heapUsed)} MB`);
  const child = spawn(process.execPath, [fileURLToPath(new URL("file:///Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🔭️assimp/🟦️.ts")), JSON.stringify(["x"])], { stdio: ["pipe", "pipe", "ignore"] });
  let peak = 0;
  const timer = setInterval(() => { try { peak = Math.max(peak, Number(execFileSync("ps", ["-o", "rss=", "-p", String(child.pid)]).toString().trim()) / 1024); } catch {} }, 200);
  const out: Buffer[] = [];
  child.stdout.on("data", (c: Buffer) => out.push(c));
  t = performance.now();
  child.stdin.end(bytes);
  await new Promise((r) => child.on("close", r));
  clearInterval(timer);
  console.log(`[fbx] assimp child ${Math.round(performance.now() - t)} ms, peak ${Math.round(peak)} MB, answer ${Buffer.concat(out).toString().slice(0, 160)}`);
} finally { rmSync(dir, { recursive: true, force: true }); }
process.exit(0);
