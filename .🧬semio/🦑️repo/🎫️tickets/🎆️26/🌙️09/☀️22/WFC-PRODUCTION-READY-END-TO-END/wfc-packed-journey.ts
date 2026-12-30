/** 🀄️ Runs WFC editing, history, solve controls and reload against the packed Pages site. */
import { packedReceiptDigestV1, servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { configure } from "@semio-tech/framework-time-travel-ts/testing/arguments";
import { verdicts } from "@semio-tech/framework-time-travel-ts/testing/report";
import { completePackedJourney } from "./packed-journey-verdicts.ts";
import type { TimeTravelScenarioV1 } from "@semio-tech/framework-time-travel-ts/testing/scenario";
import { SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { runProbe } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️time-travel/🎪️run/🟦️.ts";
import cases from "./wfc-browser-cases.json" with { type: "json" };
import { createWfcScenario } from "./wfc-browser-scenario.ts";
import { packedCanvasWitnessSetting, setCanvasWitness } from "./wfc-commit-trace.ts";

const [folder, ...requested] = process.argv.slice(2);
assert.ok(folder, "Pass the published packed WFC directory and optionally its editor IDs");
const variants = requested.length ? requested : cases.variants.map(row => row.variant);
assert.equal(new Set(variants).size, variants.length, "Duplicate editor IDs");
const root = resolve(folder);
const manifestPath = join(root, SITE_MANIFEST);
const manifestBytes = await readFile(manifestPath);
const publicationManifestSha256 = packedReceiptDigestV1(manifestBytes);
const receipt = JSON.parse(manifestBytes.toString("utf8")) as { version: number; files: { path: string }[] };
assert.equal(receipt.version, 1, "Expected the dedicated site publication manifest");
const files = new Set(receipt.files.map(file => file.path));
for (const variant of variants) {
  assert.ok(cases.variants.some(row => row.variant === variant), "Unknown WFC editor " + variant);
  assert.ok(files.has(variant + "/index.html"), "Missing packed route for " + variant);
}

const workspace = resolve(import.meta.dir, "../../../../../../..");
const evidence = join(import.meta.dir, "🗑️generated", "pkg-journey");
const controller = new AbortController();
const interrupt = () => controller.abort();
const originalWitness = process.env.WFC_CANVAS_WITNESS;
const hosted = await servePackedSiteV1(root, publicationManifestSha256);
const { origin } = hosted;
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);

try {
  for (const variant of variants) {
    if (controller.signal.aborted) break;
    try {
      setCanvasWitness(process.env, packedCanvasWitnessSetting(originalWitness));
      const steps = [...cases.acceptance.steps, 103];
      const journey = createWfcScenario(variant, false, false, true);
      const scenario = { ...journey, order: steps, stepNumbers: steps } as TimeTravelScenarioV1<object>;
      const route = new URL("/" + variant + "/", origin).href;
      configure(["--universal", "--serve", route, "--renderer", "react", "--locales", "en,de", "--only", [...steps, 9].join(",")], join(evidence, variant), controller.signal, scenario);
      const result = await runProbe(workspace);
      console.log(JSON.stringify({ variant, publicationManifestSha256, result }));
      assert.ok(result.verdicts && !result.failed && !result.uncaught && !result.hard && result.invalidatedBy === null && completePackedJourney(controller.signal.aborted, verdicts, ["en", "de"], [...steps, 9]), variant + " acceptance failed or omitted a required locale or step");
    } catch (error) {
      console.error(variant, error);
      process.exitCode = 1;
    }
  }
  if (controller.signal.aborted) process.exitCode = 1;
} finally {
  setCanvasWitness(process.env, originalWitness);
  process.off("SIGINT", interrupt);
  process.off("SIGTERM", interrupt);
  await hosted.close();
}
