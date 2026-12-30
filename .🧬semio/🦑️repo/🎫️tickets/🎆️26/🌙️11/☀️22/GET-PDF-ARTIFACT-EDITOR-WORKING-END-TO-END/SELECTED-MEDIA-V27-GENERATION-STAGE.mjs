// 🧱️ Re-derives the synthetic generation-stage descriptors with the owner codec under isolated policies.
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { decodePackValue } from "@semio-tech/framework/packs";
import { mock } from "bun:test";

const root = "🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧪️tests/🧫️fixtures";
const file = `${root}/🧱️generation-stage/🔣️.json`, source = await readFile(file, "utf8"), fixture = JSON.parse(source);
const actor = JSON.parse(await readFile(`${root}/🌐️browser-actor/🔣️.json`, "utf8"));
const component = Buffer.from(fixture.componentHex, "hex"), schema = await import("@semio-tech/framework/directory/schema");
const moduleUrl = pathToFileURL(resolve("🌎️hub/🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts")).href;
mock.module("@semio-tech/framework/directory/schema", () => ({ ...schema, DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1: 26 }));
const old = await import(`${moduleUrl}?selected-media-v26`);
const before = old.trustedBootstrapStageFixturePackages(fixture, actor.closed, component);
const pattern = /("appChannelVersion"\s*:\s*)26\b/g;
if ([...source.matchAll(pattern)].length !== 4) throw Error("unexpected generation-stage protocol inventory");
const output = source.replace(pattern, (_, prefix) => `${prefix}27`), revised = JSON.parse(output);
mock.module("@semio-tech/framework/directory/schema", () => ({ ...schema, DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1: 27 }));
const next = await import(`${moduleUrl}?selected-media-v27`);
const after = next.trustedBootstrapStageFixturePackages(revised, actor.closed, component);
for (const name of ["gis", "stdio", "stdio-text"]) {
  const first = before.descriptors.get(name), second = after.descriptors.get(name);
  if (!first || !second || Buffer.from(first).equals(Buffer.from(second)) || decodePackValue(second).executionProtocol.appChannelVersion !== 27) throw Error(`descriptor re-derivation failed: ${name}`);
}
export const regeneratedFiles = { [file]: { before: source, after: output } };
console.log("owner codec re-derived all three stage descriptors from v27; no files changed");
