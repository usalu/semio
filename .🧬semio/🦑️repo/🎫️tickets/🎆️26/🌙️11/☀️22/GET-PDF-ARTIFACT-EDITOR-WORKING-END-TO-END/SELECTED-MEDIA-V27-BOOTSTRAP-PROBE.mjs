// 🧪️ Uses the existing bootstrap codec under an isolated mocked v27 policy; never writes product files.
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import { mock } from "bun:test";

const base = "🌎️hub/🏗️bootstrap/🧾️provenance";
const file = "🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧪️tests/🧫️fixtures/🧬️stdio-gis-bootstrap/🔣️.json";
const source = await readFile(file, "utf8"), fixture = JSON.parse(source);
const stdio = JSON.parse(await readFile(fixture.sources.stdioReceipts, "utf8"));
const gis = JSON.parse(await readFile(fixture.sources.gisReceipts, "utf8"));
const { projectTrustedBootstrapCodecsV1 } = await import(pathToFileURL(resolve(base, "🗃️bootstrap-bundle/🟦️.ts")).href);
const codecs = { ...projectTrustedBootstrapCodecsV1(stdio, gis).codecs, "stdio-text": [] };
const moduleUrl = pathToFileURL(resolve(base, "🧮️bootstrap-claims/🟦️.ts")).href;
const schema = await import("@semio-tech/framework/directory/schema");
mock.module("@semio-tech/framework/directory/schema", () => ({ ...schema, DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1: 26 }));
const original = await import(`${moduleUrl}?selected-media-v26`);
const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
if (hash(original.trustedBootstrapProfileEncoding(fixture.profile, codecs)) !== fixture.profile.generationId) throw Error("live fixture does not match the owner codec");
mock.module("@semio-tech/framework/directory/schema", () => ({ ...schema, DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1: 27 }));
const revisedCodec = await import(`${moduleUrl}?selected-media-v27`);
const revised = structuredClone(fixture.profile);
for (const item of revised.packages) {
  if (item.executionProtocol.appChannelVersion !== 26) throw Error("unexpected bootstrap channel");
  item.executionProtocol.appChannelVersion = 27;
}
const next = hash(revisedCodec.trustedBootstrapProfileEncoding(revised, codecs));
if (next === fixture.profile.generationId) throw Error("v27 generation must differ");
const versions = /("appChannelVersion"\s*:\s*)26\b/g;
if ([...source.matchAll(versions)].length !== 3 || source.split(fixture.profile.generationId).length - 1 !== 4) throw Error("bootstrap fixture references changed");
const output = source.replace(versions, (_, prefix) => `${prefix}27`).split(fixture.profile.generationId).join(next);
const checked = JSON.parse(output);
if (checked.profile.generationId !== next || hash(revisedCodec.trustedBootstrapProfileEncoding(checked.profile, codecs)) !== next) throw Error("re-derived bootstrap profile did not round-trip");
export const regeneratedFiles = { [file]: { before: source, after: output } };
console.log("owner codec verified and re-derived the bootstrap generation and all four local references; no files changed");
