import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";

const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts";
const dev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧾️browser-artifact";
const { assertArtifactGenerationMatchV1 } = await import(pathToFileURL(resolve(repo, "👓️reading/📚️group/🎫️generation/🟦️.ts")));
const { browserArtifactRecordV1 } = await import(pathToFileURL(resolve(dev, "🟦️.ts")));
const schema = JSON.parse(readFileSync(resolve(dev, "🧬️schema/🔣️.json"), "utf8"));
const fixture = JSON.parse(readFileSync(new URL("./draw-vite-generation.json", import.meta.url), "utf8"));
const validate = new Ajv().compile(schema);
const payload = fixture.files;
const owner = "os-dev:draw:react";
const path = resolve("fixture-output");
const custody = ".semio-artifact.json";
const original = { ...payload, [custody]: JSON.stringify({ version: 1, owner, files: Object.keys(payload).sort() }) };
const rows = files => Object.entries(files).map(([path, text]) => ({
  path, bytes: Buffer.byteLength(text), sha256: createHash("sha256").update(text).digest("hex"),
}));
for (const row of fixture.cases) {
  if (["command", "failed", "absent", "duplicate"].includes(row.change)) continue;
  const live = { ...original };
  const pathChanged = row.change === "directory";
  const ownerChanged = row.change === "owner";
  const changedFile = { output: "assets/main.js", witness: ".semio-vite-sources.json", custody, extra: "assets/extra.js" }[row.change];
  if (changedFile) live[changedFile] = "bytes from a later writer";
  const generation = {
    path: pathChanged ? resolve("different-output") : path,
    owner: ownerChanged ? "os-dev:other:react" : owner,
    files: rows(original),
  };
  const emitted = JSON.parse(browserArtifactRecordV1(generation));
  assert.equal(validate(emitted), true, row.name);
  const bytes = rows(live);
  const member = {
    path, owner, files: Object.keys(payload),
    fileDigests: Object.fromEntries(bytes.map(row => [row.path, row.sha256])),
    fileBytes: Object.fromEntries(bytes.map(row => [row.path, row.bytes])),
  };
  const check = () => assertArtifactGenerationMatchV1({
    version: 1, artifacts: [generation],
  }, [member]);
  if (row.valid) assert.doesNotThrow(check, row.name);
  else assert.throws(check, row.name);
}
console.log("Browser artifact schema and independent generation comparator verified the output fixture");
