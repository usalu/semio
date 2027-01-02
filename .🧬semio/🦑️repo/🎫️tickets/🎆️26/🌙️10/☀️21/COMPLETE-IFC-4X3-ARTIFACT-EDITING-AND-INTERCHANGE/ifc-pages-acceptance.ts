/** 🎭 Runs focused IFC browser acceptance against an emitted Pages directory. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { unzipSync } from "fflate";
import { pathToFileURL } from "node:url";
import browserPlan from "./ifc-native-browser-outcome-cases.json";
import { ifcBrowserJourneyPatternV1, requireIfcBrowserOutcome } from "./ifc-native-browser-outcome.ts";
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
  const selectedExportFile = join(run, "native-selected-wall.ifc");
  const germanExportFile = join(run, "native-german-wall.ifc");
  const keptExportFile = join(run, "native-kept-wall.ifc");
  const columnExportFile = join(run, "native-official-column.ifc");
  const columnUnsetExportFile = join(run, "native-official-column-unset.ifc");
  const columnEmptyExportFile = join(run, "native-official-column-empty.ifc");
  const zipExportFile = join(run, "native-round-trip.ifczip");
  const zipRawExportFile = join(run, "native-zip-member.ifc");
  const editionDownloads = { IFC4: join(run, "native-ifc4.ifc"), IFC2X3: join(run, "native-ifc2x3.ifc") };
  const reporterFile = join(run, "playwright.json");
  const config = resolve("🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/🎚️config/🟦️.ts");
  const runner = createRequire(config).resolve("@playwright/test/cli");
  const fixtures = resolve("🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🏗️ifc");
  const fixture = join(fixtures, "🔣️.json");
  const selectedFixture = join(fixtures, "selected-name.json");
  const columnFixture = join(fixtures, "official-column-name.json");
  const columnWorkflow = JSON.parse(await readFile(columnFixture, "utf8")) as { sample: string };
  const selectedWorkflow = JSON.parse(await readFile(selectedFixture, "utf8")) as { sample: string; germanEditedName: string };
  const workflow = JSON.parse(await readFile(fixture, "utf8")) as { sample: string; wall: { originalName: string }; otherEditions: { sample: string }[] };
  const modelInputs = [workflow.sample, selectedWorkflow.sample, ...workflow.otherEditions.map(edition => edition.sample), columnWorkflow.sample].map(path => resolve(path));
  const oracle = join(import.meta.dirname, "ifc-browser-wall-oracle.mjs");
  const columnOracle = join(import.meta.dirname, "ifc-official-column-name-webifc.test.ts");
  const editionOracle = join(import.meta.dirname, "ifc-other-edition-webifc.test.ts");
  const webIfc = resolve(process.env.IFC_WEBIFC_PROOF_ROOT ?? join(generated, "web-ifc-proof"));
  const acceptance = resolve("🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🟦️.ts");
  const gateInputs = ["ifc-pages-acceptance.ts", "ifc-native-browser-outcome.ts", "ifc-native-browser-outcome-cases.json"].map(name => join(import.meta.dirname, name));
  const playProofHelpers = [join(dirname(acceptance), "ifc-file-transfers.ts"), join(dirname(acceptance), "🖼️visible-content/🟦️.ts"),
    resolve("🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/📦️release/🎭️fixture/🟦️.ts"),
    resolve("✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts")];
  const proofInputs = [...gateInputs, acceptance, ...playProofHelpers, config, fixture, selectedFixture, join(fixtures, "selected-name.schema.json"), join(fixtures, "selected-name.ts"), columnFixture, join(fixtures, "official-column-name.ts"), ...modelInputs, oracle, columnOracle, editionOracle, join(webIfc, "package.json"), join(webIfc, "web-ifc-api-node.js"), join(webIfc, "web-ifc-node.wasm")];
  const fingerprints = () => Promise.all(proofInputs.map(async path => createHash("sha256").update(await readFile(path)).digest("hex")));
  assert.equal(JSON.parse(await readFile(join(webIfc, "package.json"), "utf8")).version, "0.0.81", "The native exchange oracle requires the pinned WebIFC version");
  const originalProofInputs = await fingerprints();
  const evidence = await withReceiptSiteV1(candidate.root, receipt, generated, control.signal, async origin => {
    await execute([runner, "test", "--config", config, "🎭️acceptance/🟦️.ts",
      "--grep", ifcBrowserJourneyPatternV1(browserPlan.titles), "--output", join(run, "pw"), "--reporter", "list,json"], {
      PLAYWRIGHT_BASE_URL: origin,
      PLAY_E2E_IFC_ROUTE: "./",
      PLAY_E2E_IFC_TIMINGS: timingFile,
      PLAY_E2E_IFC_EXPORT: exportFile,
      PLAY_E2E_IFC_SELECTED_EXPORT: selectedExportFile,
      PLAY_E2E_IFC_GERMAN_EXPORT: germanExportFile,
      PLAY_E2E_IFC_KEPT_EXPORT: keptExportFile,
      PLAY_E2E_IFC_COLUMN_EXPORT: columnExportFile,
      PLAY_E2E_IFC_COLUMN_UNSET_EXPORT: columnUnsetExportFile,
      PLAY_E2E_IFC_COLUMN_EMPTY_EXPORT: columnEmptyExportFile,
      PLAY_E2E_IFC_ZIP_EXPORT: zipExportFile,
      PLAY_E2E_IFC_ZIP_RAW_EXPORT: zipRawExportFile,
      IFC_BROWSER_EXPORT_IFC4: editionDownloads.IFC4,
      IFC_BROWSER_EXPORT_IFC2X3: editionDownloads.IFC2X3,
      PLAY_E2E_IFC_POC: "0",
      PLAYWRIGHT_JSON_OUTPUT_FILE: reporterFile,
    });
    const passedJourneys = requireIfcBrowserOutcome(JSON.parse(await readFile(reporterFile, "utf8")), browserPlan.titles);
    const timings = JSON.parse(await readFile(timingFile, "utf8"));
    assert.ok(Number.isFinite(timings.selectedNameToHistoryAndInspectorMs), "The native selected Name edit timing is missing");
    await execute([oracle, fixture, exportFile, webIfc], {}, "node");
    await execute([oracle, selectedFixture, selectedExportFile, webIfc], {}, "node");
    await execute([oracle, selectedFixture, germanExportFile, webIfc, selectedWorkflow.germanEditedName], {}, "node");
    await execute([oracle, selectedFixture, keptExportFile, webIfc], {}, "node");
    await execute(["test", columnOracle], {
      IFC_OFFICIAL_COLUMN_BROWSER_EXPORT: columnExportFile,
      IFC_OFFICIAL_COLUMN_BROWSER_UNSET_EXPORT: columnUnsetExportFile,
      IFC_OFFICIAL_COLUMN_BROWSER_EMPTY_EXPORT: columnEmptyExportFile,
      IFC_WEBIFC_PROOF_ROOT: webIfc,
    });
    await execute(["test", editionOracle], {
      IFC_BROWSER_EXPORT_IFC4: editionDownloads.IFC4,
      IFC_BROWSER_EXPORT_IFC2X3: editionDownloads.IFC2X3,
      IFC_WEBIFC_PROOF_ROOT: webIfc,
    });
    const [zipBytes, zipRaw] = await Promise.all([readFile(zipExportFile), readFile(zipRawExportFile)]);
    const zipMembers = Object.entries(unzipSync(zipBytes));
    assert.equal(zipMembers.length, 1, "The mounted IFCZIP must hold one model");
    assert.equal(zipMembers[0][0], "Archive journey.ifc");
    assert.deepEqual(Buffer.from(zipMembers[0][1]), zipRaw, "The IFCZIP member differs from the native STEP download");
    await execute([oracle, fixture, zipRawExportFile, webIfc, workflow.wall.originalName], {}, "node");
    const ifcZipExportSha256 = createHash("sha256").update(zipBytes).digest("hex");
    const wallExportSha256 = createHash("sha256").update(await readFile(exportFile)).digest("hex");
    const selectedWallExportSha256 = createHash("sha256").update(await readFile(selectedExportFile)).digest("hex");
    const germanWallExportSha256 = createHash("sha256").update(await readFile(germanExportFile)).digest("hex");
    const keptWallExportSha256 = createHash("sha256").update(await readFile(keptExportFile)).digest("hex");
    const columnDownloads = [columnExportFile, columnUnsetExportFile, columnEmptyExportFile];
    const [columnExportSha256, columnUnsetExportSha256, columnEmptyExportSha256] = await Promise.all(columnDownloads.map(async path => createHash("sha256").update(await readFile(path)).digest("hex")));
    const [ifc4ExportSha256, ifc2x3ExportSha256] = await Promise.all(Object.values(editionDownloads).map(async path => createHash("sha256").update(await readFile(path)).digest("hex")));
    return { passedJourneys, evidenceDirectory: run, timings, wallExportSha256, selectedWallExportSha256, germanWallExportSha256, keptWallExportSha256, columnExportSha256, columnUnsetExportSha256, columnEmptyExportSha256, ifc4ExportSha256, ifc2x3ExportSha256, ifcZipExportSha256, webIfcVersion: "0.0.81" };
  });
  await verify();
  assert.deepEqual(await fingerprints(), originalProofInputs, "The native exchange proof inputs changed during acceptance");
  control.signal.throwIfAborted();
  console.log(JSON.stringify({ ...evidence, acceptedReceiptSha256: receipt }));
}

try {
  console.log(JSON.stringify(candidate));
  if (mode === "--poc") {
    const smoke = ["ifc-original-export-browser.test.ts", "ifc-i-profile-browser.test.ts", "ifc-prism-browser.test.ts"];
    const generated = join(import.meta.dirname, "🗑️generated");
    await mkdir(generated, { recursive: true });
    const capture = process.env.IFC_CAPTURE_DIR ?? await mkdtemp(join(generated, "ifc-poc-smoke-"));
    await execute(["test", ...smoke.map(file => join(import.meta.dirname, file))], {
      IFC_POC_TEST_DIR: candidate.root, IFC_CAPTURE_DIR: capture,
    });
    console.log(JSON.stringify({ evidenceDirectory: capture }));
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
