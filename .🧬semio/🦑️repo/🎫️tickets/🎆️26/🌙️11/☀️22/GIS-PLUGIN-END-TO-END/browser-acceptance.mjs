import { fileURLToPath, pathToFileURL } from "node:url";
import { resolve } from "node:path";

const ticket = fileURLToPath(new URL(".", import.meta.url));
const terrain = resolve(ticket, "../../☀️20/GIS-TERRAIN-AND-OVERLAYS-END-TO-END");
const map = resolve(ticket, "../../../🌙️08/☀️29/GIS-MAP-END-TO-END");
process.env.SEMIO_GIS_ACCEPTANCE_OUTPUT_DIR = resolve(ticket, "🗑️generated");
process.env.GIS_CHROMIUM_CHANNEL ??= "chrome";
const shellBase = new URL(process.env.SEMIO_GIS_ACCEPTANCE_BASE_URL ?? "http://127.0.0.1:6070/");
if (shellBase.protocol !== "http:" || shellBase.hostname !== "127.0.0.1" || shellBase.username || shellBase.password || shellBase.pathname !== "/" || shellBase.search || shellBase.hash) throw new Error("Expected the announced loopback playground URL");
const cases = {
  gis2d: [[resolve(map, "📜️devices.mjs"), "http://127.0.0.1:6040/?example=demo", "--browser=chromium", "--device=Desktop Chrome", "--edit", "--modes"]],
  gis3d: [
    [resolve(terrain, "verify-terrain-browser.mjs"), "http://127.0.0.1:6083/?example=demo"],
    [resolve(terrain, "verify-terrain-exchange-browser.mjs"), "http://127.0.0.1:6083/?example=demo"],
    ...[[], ["--nodata"], ["--repair-nodata"]].map(flags => [resolve(terrain, "verify-terrain-maximum-grid-browser.mjs"), "http://127.0.0.1:6083/?example=demo", ...flags]),
  ],
  shell: [[resolve(terrain, "verify-s-shell-terrain.mjs"), shellBase.href, "--exchange", "--capture-map-viewer"]],
  "shell-first": [
    [resolve(terrain, "verify-s-shell-terrain.mjs"), shellBase.href, "--map-only", "--capture-map-viewer"],
    [resolve(terrain, "verify-s-shell-terrain.mjs"), shellBase.href, "--capture-map-viewer"],
  ],
  "shell-map": [[resolve(terrain, "verify-s-shell-terrain.mjs"), shellBase.href, "--map-only", "--capture-map-viewer"]],
  "shell-index": [[resolve(terrain, "verify-s-shell-terrain.mjs"), shellBase.href, "--space-index"]],
};
const selected = process.argv[2];
if (!Object.hasOwn(cases, selected) || process.argv.length !== 3) throw new Error("usage: repo tools exec node -- browser-acceptance.mjs <gis2d|gis3d|shell|shell-first|shell-map|shell-index>");
if (selected === "shell-first" || selected === "shell-map") process.env.SEMIO_GIS_FIRST_OPEN_TIMEOUT_MS ??= "7200000";
const health = await fetch(cases[selected][0][1], { signal: AbortSignal.timeout(5000) });
if (!health.ok) throw new Error(`Playground returned HTTP ${health.status}`);
await health.body?.cancel();
let failures = 0;
const originalArgs = process.argv;
for (const [index, args] of cases[selected].entries()) {
  const flow = args.includes("--map-only") ? "signed-map" : selected === "shell-first" ? "signed-full" : selected;
  console.log(JSON.stringify({ event: "start", stage: selected, flow, test: args[0], args: args.slice(1) }));
  process.argv = [originalArgs[0], ...args];
  process.exitCode = 0;
  let failed = false;
  try {
    await import(pathToFileURL(args[0]).href + "?acceptance=" + index);
    if (process.exitCode) failed = true;
  } catch (error) {
    failed = true;
    console.error(error);
  }
  if (failed) failures++;
  console.log(JSON.stringify({ event: "finish", stage: selected, flow, test: args[0], status: failed ? 1 : 0 }));
}
process.argv = originalArgs;
process.exitCode = failures ? 1 : 0;
