/** 🎭 Runs focused IFC browser acceptance against an emitted Pages directory. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import browserPlan from "./ifc-native-browser-outcome-cases.json";
import { requireIfcBrowserOutcome } from "./ifc-native-browser-outcome.ts";
import { inspectIfcPagesCandidate } from "./ifc-pages-size.ts";
import { parseJourneySiteV1, withReceiptSiteV1 } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🌐️candidate.ts";

const [directory, mode, pin, ...extra] = process.argv.slice(2);
assert.ok(directory, "Pass the exact candidate directory");
assert.ok(extra.length === 0 && (mode === "--poc" && pin === undefined || mode === "--receipt-sha256" && pin !== undefined), "Pass the producer's --receipt-sha256 <digest> or run the standalone --poc smoke test");
const site = mode === "--poc" ? undefined : parseJourneySiteV1(["--candidate", directory, mode, pin!]);
const candidate = await inspectIfcPagesCandidate(directory);
const control = new AbortController();
const cancel = () => control.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);

async function execute(args: string[], env: Record<string, string>, runtime: "bun" | "node" = "bun"): Promise<void> {
  const child = spawn("repo", ["tools", "exec", "--light", runtime, "--", ...args], {
    env: { ...process.env, ...env },
    stdio: "inherit",
    signal: control.signal,
  });
  const [code] = await once(child, "close");
  assert.equal(code, 0, "IFC Pages browser acceptance failed");
}

async function nativeAcceptance(receipt: string): Promise<void> {
  const inventory = await readFile(join(candidate.root, ".semio-site.json")).catch(() => undefined);
  assert.ok(inventory, "Native acceptance requires the emitted component release inventory .semio-site.json");
  assert.equal(createHash("sha256").update(inventory).digest("hex"), receipt, "The candidate differs from the producer receipt");
  const { readSitePromotionCandidateV1 } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts")).href);
  const verify = async () => {
    await readSitePromotionCandidateV1(candidate.root, receipt, control.signal);
    const { files } = JSON.parse(inventory.toString("utf8")) as { files: unknown[] };
    const { count } = await inspectIfcPagesCandidate(candidate.root);
    assert.equal(count, files.length + 1, "The candidate serves files outside the publication inventory");
  };
  await verify();
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const run = await mkdtemp(join(generated, "ifc-acceptance-"));
  const timingFile = join(run, "ifc-timings.json");
  const exportFile = join(run, "native-wall.ifc");
  const reporterFile = join(run, "playwright.json");
  const config = resolve("🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/🎚️config/🟦️.ts");
  const runner = createRequire(config).resolve("@playwright/test/cli");
  const fixture = resolve("🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🏗️ifc/🔣️.json");
  const workflow = JSON.parse(await readFile(fixture, "utf8")) as { sample: string; otherEditions: { sample: string }[] };
  const modelInputs = [workflow.sample, ...workflow.otherEditions.map(edition => edition.sample), "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/column-extruded-solid.ifc"].map(path => resolve(path));
  const oracle = join(import.meta.dirname, "ifc-browser-wall-oracle.mjs");
  const webIfc = resolve(process.env.IFC_WEBIFC_PROOF_ROOT ?? join(generated, "web-ifc-proof"));
  const acceptance = resolve("🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🟦️.ts");
  const proofInputs = [acceptance, config, fixture, ...modelInputs, oracle, join(webIfc, "package.json"), join(webIfc, "web-ifc-api-node.js"), join(webIfc, "web-ifc-node.wasm")];
  const fingerprints = () => Promise.all(proofInputs.map(async path => createHash("sha256").update(await readFile(path)).digest("hex")));
  assert.equal(JSON.parse(await readFile(join(webIfc, "package.json"), "utf8")).version, "0.0.81", "The native exchange oracle requires the pinned WebIFC version");
  const originalProofInputs = await fingerprints();
  await withReceiptSiteV1(candidate.root, receipt, generated, control.signal, async origin => {
    await execute([runner, "test", "--config", config, "🎭️acceptance/🟦️.ts",
      "--grep", "native IFC (wall|edition|geometry)", "--output", join(run, "pw"), "--reporter", "list,json"], {
      PLAYWRIGHT_BASE_URL: origin,
      PLAY_E2E_IFC_ROUTE: "./",
      PLAY_E2E_IFC_TIMINGS: timingFile,
      PLAY_E2E_IFC_EXPORT: exportFile,
      PLAY_E2E_IFC_POC: "0",
      PLAYWRIGHT_JSON_OUTPUT_FILE: reporterFile,
    });
    const passedJourneys = requireIfcBrowserOutcome(JSON.parse(await readFile(reporterFile, "utf8")), browserPlan.titles);
    const timings = JSON.parse(await readFile(timingFile, "utf8"));
    await execute([oracle, fixture, exportFile, webIfc], {}, "node");
    assert.deepEqual(await fingerprints(), originalProofInputs, "The native exchange proof inputs changed during acceptance");
    const wallExportSha256 = createHash("sha256").update(await readFile(exportFile)).digest("hex");
    await verify();
    console.log(JSON.stringify({ passedJourneys, acceptedReceiptSha256: receipt, evidenceDirectory: run, timings, wallExportSha256, webIfcVersion: "0.0.81" }));
  });
}

try {
  console.log(JSON.stringify(candidate));
  if (mode === "--poc") {
    const smoke = ["ifc-original-export-browser.test.ts", "ifc-i-profile-browser.test.ts", "ifc-prism-browser.test.ts"];
    await execute(["test", ...smoke.map(file => join(import.meta.dirname, file))], { IFC_POC_TEST_DIR: candidate.root });
  } else {
    assert.ok(site?.mode === "candidate");
    await nativeAcceptance(site.receiptSha256);
  }
} catch (error) {
  if (!control.signal.aborted) throw error;
  process.exitCode = 130;
} finally {
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
}
