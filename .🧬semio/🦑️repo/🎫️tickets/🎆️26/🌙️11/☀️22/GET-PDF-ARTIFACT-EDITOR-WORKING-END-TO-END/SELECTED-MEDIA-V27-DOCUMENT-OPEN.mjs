// 🧭️ Re-derives test-only open-plan catalog commitments with the existing owner oracle.
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { mock } from "bun:test";

const directory = "🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📇️directory";
const planFile = `${directory}/🧭️document-open-plan-v1.json`, browserFile = `${directory}/🌐️browser-document-open-v1.json`;
const planText = await readFile(planFile, "utf8"), browserText = await readFile(browserFile, "utf8");
const plan = JSON.parse(planText), browser = JSON.parse(browserText);
const schema = await import("@semio-tech/framework/directory/schema");
const moduleUrl = pathToFileURL(resolve("🌎️hub/🧪️tests/🗺️open-plan-checks/🟦️.ts")).href;
mock.module("@semio-tech/framework/directory/schema", () => ({ ...schema, DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1: 26 }));
const old = await import(`${moduleUrl}?selected-media-v26`);
const before = old.documentOpenCatalogEncoding(plan.catalogRows);
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
if (before.toString("hex") !== plan.catalogEncoding.expectedHex || digest(before) !== plan.catalogEncoding.expectedGenerationId) throw Error("live catalog commitment does not match the owner oracle");
const rows = structuredClone(plan.catalogRows);
for (const row of rows) {
  if (row.package.executionProtocol.appChannelVersion !== 26) throw Error("unexpected catalog protocol");
  row.package.executionProtocol.appChannelVersion = 27;
}
mock.module("@semio-tech/framework/directory/schema", () => ({ ...schema, DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1: 27 }));
const next = await import(`${moduleUrl}?selected-media-v27`);
const encoded = next.documentOpenCatalogEncoding(rows), generation = digest(encoded), previous = plan.catalogEncoding.expectedGenerationId;
if (generation === previous || browser.plan.catalog.generationId !== previous || browser.installedTarget.catalog.generationId !== previous) throw Error("open-plan fixture identities diverged");
const protocol = /("appChannelVersion"\s*:\s*)26\b/g;
if ([...planText.matchAll(protocol)].length !== 3 || [...browserText.matchAll(protocol)].length !== 2 || planText.split(previous).length - 1 !== 2 || browserText.split(previous).length - 1 !== 2 || planText.split(plan.catalogEncoding.expectedHex).length !== 2) throw Error("open-plan reference inventory changed");
const replace = text => text.replace(protocol, (_, prefix) => `${prefix}27`).split(previous).join(generation);
const planOutput = replace(planText).replace(plan.catalogEncoding.expectedHex, encoded.toString("hex")), browserOutput = replace(browserText);
const checked = JSON.parse(planOutput), checkedBrowser = JSON.parse(browserOutput);
if (next.documentOpenCatalogEncoding(checked.catalogRows).toString("hex") !== checked.catalogEncoding.expectedHex || digest(next.documentOpenCatalogEncoding(checked.catalogRows)) !== checked.validPlan.catalog.generationId || checkedBrowser.plan.catalog.generationId !== generation || checkedBrowser.installedTarget.catalog.generationId !== generation) throw Error("v27 open-plan commitment did not round-trip");
export const regeneratedFiles = { [planFile]: { before: planText, after: planOutput }, [browserFile]: { before: browserText, after: browserOutput } };
console.log("owner oracle re-derived open-plan catalog bytes and both browser commitments; no files changed");
