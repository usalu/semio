import assert from "node:assert/strict";
import { readFile, realpath } from "node:fs/promises";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { assertRasterCatalogCandidate } from "./raster-catalog-candidate.ts";

export async function planRasterCollaboration(captureInput: string, generatedRoot: string, scenarioPath: string) {
  const root = await realpath(generatedRoot), capturePath = await realpath(resolve(captureInput));
  const within = relative(root, capturePath);
  assert(within && within !== ".." && !within.startsWith(".." + sep) && !isAbsolute(within), "Capture must be inside the ticket generated directory");
  const capture = JSON.parse(await readFile(capturePath, "utf8"));
  const receipt = JSON.parse(await readFile(capture.receipt.path, "utf8"));
  const args = capture.command;
  assert(Array.isArray(args) && JSON.stringify(args) === JSON.stringify(receipt.args), "Capture and receipt commands must agree");
  const release = args.includes("--release") || args.some((value: unknown, i: number) => value === "--profile" && args[i + 1] === "release") || args.includes("--profile=release");
  assert(release && args.includes("wasm32-wasip2") && args.includes("semio-hub-raster-component"), "Exact Raster wasm32-wasip2 release capture required");
  const candidates = [...new Set((receipt.strings ?? []).filter((s: unknown): s is string => typeof s === "string" && isAbsolute(s) && basename(s) === "semio_hub_raster_component.wasm"))];
  assert.equal(candidates.length, 1, "One retained Raster artifact path required");
  const witness = await assertRasterCatalogCandidate(capturePath, candidates[0]!);
  const argv = ["repo", "run", "os-hub:dev-collaboration", "--configuration=release", "--exclude-dependencies", "--", "--ticket-scenario", resolve(scenarioPath), "--candidate-capture", capturePath];
  return { capturePath, artifact: candidates[0]!, ...witness, argv };
}

if (import.meta.main) {
  const [mode, capture] = process.argv.slice(2);
  assert((mode === "--plan" || mode === "--run") && capture, "Use --plan|--run <ticket-generated release capture>");
  const environment = process.env;
  for (const key of ["S_COLLAB_HUB_URL", "S_COLLAB_OUT", "S_COLLAB_HUB_DATA", "S_COLLAB_HUB_BINARY", "S_COLLAB_HUB_PORT", "S_COLLAB_USER1_PORT", "S_COLLAB_USER2_PORT", "S_COLLAB_SKIP_ACTIVATE"]) assert(!environment[key], "Refusing external or overridden collaboration resource: " + key);
  const plan = await planRasterCollaboration(capture, join(import.meta.dir, "🗑️generated"), join(import.meta.dir, "raster-collab-entry.ts"));
  console.log(JSON.stringify({ mode, ...plan }, null, 2));
  if (mode === "--run") {
    assert.equal(environment.RASTER_COLLAB_HEADFUL_SLOT, "reserved", "Reserve the single headed browser slot before --run");
    const child = Bun.spawn(plan.argv, { cwd: process.cwd(), env: environment, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
    process.exit(await child.exited);
  }
}
