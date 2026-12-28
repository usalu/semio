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

const [directory, mode] = process.argv.slice(2);
assert.ok(directory, "Pass the exact candidate directory");
assert.ok(mode === undefined || mode === "--poc", "Use --poc for the proof-of-concept smoke test");
const candidate = await inspectIfcPagesCandidate(directory);
const control = new AbortController();
const cancel = () => control.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
let closeServer: (() => Promise<void>) | undefined;

async function execute(args: string[], env: Record<string, string>): Promise<void> {
  const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", ...args], {
    env: { ...process.env, ...env },
    stdio: "inherit",
    signal: control.signal,
  });
  const [code] = await once(child, "close");
  assert.equal(code, 0, "IFC Pages browser acceptance failed");
}

async function nativeAcceptance(): Promise<void> {
  const inventory = await readFile(join(candidate.root, ".semio-site.json")).catch(() => undefined);
  assert.ok(inventory, "Native acceptance requires the emitted component release inventory .semio-site.json");
  const receipt = createHash("sha256").update(inventory).digest("hex");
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
  const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
  const { server, origin } = await serveStaticSite(candidate.root);
  closeServer = () => closeStaticSite(server);
  const config = resolve("🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/🎚️config/🟦️.ts");
  const runner = createRequire(config).resolve("@playwright/test/cli");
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
  await verify();
  console.log(JSON.stringify({ passedJourneys, acceptedReceiptSha256: receipt, evidenceDirectory: run, timings }));
}

try {
  console.log(JSON.stringify(candidate));
  if (mode === "--poc") {
    const smoke = ["ifc-original-export-browser.test.ts", "ifc-i-profile-browser.test.ts", "ifc-prism-browser.test.ts"];
    await execute(["test", ...smoke.map(file => join(import.meta.dirname, file))], { IFC_POC_TEST_DIR: candidate.root });
  } else {
    await nativeAcceptance();
  }
} catch (error) {
  if (!control.signal.aborted) throw error;
  process.exitCode = 130;
} finally {
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
  await closeServer?.();
}
