import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { inspectCadAppChannel } from "./preflight-cad-app-channel.mjs";

const { base, extra, cases } = JSON.parse(readFileSync(new URL("./cad-app-channel-cases.json", import.meta.url), "utf8"));

for (const row of cases) test(row.name, () => {
  const tsFields = [...base, ...extra.slice(0, row.ts)];
  const rsFields = [...base, ...extra.slice(0, row.rs)];
  const tsWire = `{ readonly SubmitMediaExport: { ${tsFields.map(field => `readonly ${field}: string | null`).join("; ")} } }`;
  const rsWire = `SubmitMediaExport { ${rsFields.map(field => `${field}: Option<String>,`).join("\n")} },`;
  const directoryImport = row.directoryImport ?? "../../../🧾️app-channel/🔢️request-sequence/🟦️.ts";
  const documentOpen = row.directory === undefined
    ? `import { APP_CHANNEL_VERSION } from "${directoryImport}";\nexport const DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1 = APP_CHANNEL_VERSION;`
    : `export const DOCUMENT_EXECUTION_PROTOCOL_APP_CHANNEL_VERSION_V1 = ${row.directory};`;
  const result = inspectCadAppChannel(JSON.stringify({ channelVersion: row.pin }), `export const APP_CHANNEL_VERSION = ${row.renderer};`, `pub const CHANNEL_VERSION: u32 = ${row.guest};`, tsWire, rsWire, documentOpen);
  const tokenize = text => text.slice(text.lastIndexOf("{") + 1, text.indexOf("}")).trim();
  assert.deepEqual(result.rendererFields, tokenize(tsWire).split(";").map(field => field.trim().split(" ")[1].slice(0, -1)));
  assert.deepEqual(result.guestFields, tokenize(rsWire).split(",").filter(field => field.trim()).map(field => field.split(":")[0].trim()));
  assert.equal(result.diagnostics.length === 0, row.valid);
  if (row.directory === 30) assert.match(result.diagnostics.join(" "), /directory 30/u);
  if (row.directory !== undefined || row.directoryImport !== undefined) {
    assert.match(result.diagnostics.join(" "), /Document-open must derive app-channel version/u);
  }
});
