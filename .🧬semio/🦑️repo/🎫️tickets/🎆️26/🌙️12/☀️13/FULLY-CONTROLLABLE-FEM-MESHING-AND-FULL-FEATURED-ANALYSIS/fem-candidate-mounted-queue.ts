import { createHash } from "node:crypto";
import { createReadStream, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [rawComponent, raw2dPort, raw3dPort] = process.argv.slice(2);
const ports = [raw2dPort, raw3dPort].map(Number);
if (!rawComponent || ports.some(port => !Number.isInteger(port) || port < 6100 || port > 65535) || ports[0] === ports[1]) {
  throw Error("Pass the linked Wasm path and two distinct isolated candidate ports");
}

const artifactHash = createHash("sha256");
for await (const chunk of createReadStream(rawComponent)) artifactHash.update(chunk);
const digest = artifactHash.digest("hex");
const previous = [
  "916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465",
  "ae9dd8143a0bb83bccd44f254b5896f4eb35168ac6321fbab9e322a7221d6738",
];
if (previous.includes(digest)) throw Error("The linked component still matches an earlier build");

const receiptPath = ["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/");
const apps = (["2d", "3d"] as const).map((dimension, index) => ({ dimension, url: new URL(`http://127.0.0.1:${ports[index]}/`) }));
const shared = [
  ["fem-mesh-window-smoke.ts", "--repeated-adds"],
  ["fem-local-mesh-size-smoke.ts"],
  ["fem-analysis-settings-smoke.ts"],
  ["fem-analysis-toolrun-smoke.ts"],
  ["fem-nodal-force-lifecycle-smoke.ts", "inspector"],
  ["fem-distributed-load-lifecycle.ts", "boundary", "command"],
  ["fem-distributed-load-lifecycle.ts", "member", "inspector"],
  ["fem-thermal-results-mounted.ts", "continuum"],
  ["fem-thermal-results-mounted.ts", "member"],
  ["fem-sibling-windows-mounted.ts"],
];
const out = join(import.meta.dir, "🗑️generated");
const report = join(out, `candidate-mounted-${ports.join("-")}.json`);
mkdirSync(out, { recursive: true });

async function verifyReceipt(url: URL) {
  const response = await fetch(new URL(receiptPath, url), { signal: AbortSignal.timeout(10_000) });
  if (!response.ok || (await response.json()).wasmSha256 !== digest) throw Error(`The receipt at ${url.href} does not match the linked Wasm`);
}

await Promise.all(apps.map(app => verifyReceipt(app.url)));
const runs: { dimension: string; scenario: string; args: string[]; exit: number }[] = [];
async function run(app: typeof apps[number], scenario: string, args: string[] = []) {
  await verifyReceipt(app.url);
  const child = Bun.spawn([process.execPath, join(import.meta.dir, scenario), app.dimension, app.url.href, ...args], {
    env: { ...process.env, FEM_EXPECTED_DIGEST: digest },
    stdin: "ignore",
    stdout: "inherit",
    stderr: "inherit",
  });
  const exit = await child.exited;
  await verifyReceipt(app.url);
  runs.push({ dimension: app.dimension, scenario, args, exit });
  writeFileSync(report, JSON.stringify({ digest, runs }, null, 2));
  return exit === 0;
}

const mounted = [];
for (const app of apps) {
  if (await run(app, "fem-candidate-boot-probe.ts")) mounted.push(app);
}
for (const [scenario, ...args] of shared) {
  for (const app of mounted) await run(app, scenario, args);
}
for (const app of mounted) {
  if (app.dimension === "3d") await run(app, "fem3d-draw-solid-smoke.ts");
}
if (runs.some(run => run.exit !== 0)) throw Error(`At least one mounted gate failed. Results saved to ${report}`);
