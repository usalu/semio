import { join } from "node:path";

const stage = join(import.meta.dir, "fem-browser-stage.ts");
const matrix = join(import.meta.dir, "matrix-v3");
const receipt = ["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/");
const previous = (process.argv[2] ?? "3b6d3e9e90f84bd24a9039219d1aecd6db848589ff44d2b0dc798866a7f5ae31").toLowerCase();
const runName = process.argv[3] ?? "wasm-fresh-1216";
if (!/^[\da-f]{64}$/u.test(previous)) throw Error("Previous component digest must be a SHA-256 hash");
if (!/^[\w-]+$/u.test(runName)) throw Error("Run name must be a name within ticket output");

async function digest(port: number) {
  try {
    const response = await fetch(`http://127.0.0.1:${port}/${receipt}`, { signal: AbortSignal.timeout(3000) });
    if (!response.ok) return undefined;
    const { wasmSha256 } = await response.json() as { wasmSha256?: string };
    return wasmSha256 && /^[\da-f]{64}$/u.test(wasmSha256) ? wasmSha256 : undefined;
  } catch {
    return undefined;
  }
}

const deadline = Date.now() + 120 * 60_000;
let hash: string | undefined;
while (Date.now() < deadline) {
  const found = await digest(6097);
  if (found && found !== previous) {
    hash = found;
    break;
  }
  await Bun.sleep(2000);
}
if (!hash) throw Error("No newly built FEM component was staged at the browser proxy");
console.log(`FEM component ${hash}`);

const runs = [
  { app: "2d", port: 6097, only: "res.mode-buckling,res.mode-return,res.play-pause,res.speed,res.resolve-after-edit,io.import-archive" },
  { app: "3d", port: 6098, upstream: 6087, only: "res.mode-modal,res.mode-buckling,res.mode-static,res.play-pause,res.speed,res.resolve-after-edit,io.import-archive" },
  { app: "viewer2d", port: 6099, upstream: 6088 },
  { app: "viewer3d", port: 6100, upstream: 6089 },
];

let failed = false;
for (const { app, port, upstream, only } of runs) {
  const proxy = upstream && Bun.spawn([process.execPath, stage, "serve", `http://127.0.0.1:${upstream}/`, String(port)], { stdout: "inherit", stderr: "inherit" });
  try {
    let served: string | undefined;
    for (let attempt = 0; attempt < 30 && served !== hash; attempt++) {
      served = await digest(port);
      if (served !== hash) await Bun.sleep(500);
    }
    if (served !== hash) throw Error(`${app} served ${served ?? "no component"} instead of ${hash}`);
    const child = Bun.spawn([
      "node", "run.mjs", app, "--url", `http://127.0.0.1:${port}/`, "--boot-timeout", "160", "--out", `../🗑️generated/${runName}-${app}`,
      ...(only ? ["--only", only] : []),
    ], { cwd: matrix, stdout: "inherit", stderr: "inherit" });
    failed = (await child.exited) !== 0 || failed;
  } catch (error) {
    console.error(error);
    failed = true;
  } finally {
    if (proxy) {
      proxy.kill();
      await proxy.exited;
    }
  }
}
process.exit(failed ? 1 : 0);
