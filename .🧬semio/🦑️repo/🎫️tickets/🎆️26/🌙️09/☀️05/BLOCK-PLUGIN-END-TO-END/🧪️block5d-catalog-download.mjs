import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { MIMEType } from "node:util";
import Ajv from "ajv";

const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json", "utf8"));
const contract = new Ajv({ strict: true }).compile({
  type: "object",
  properties: {
    filename: { type: "string", pattern: "\\.puzzle-catalog\\.json$" },
    mimeType: { const: "application/json" },
    encoding: { const: "utf-8" },
    maximumBytes: { const: 16384 },
  },
  required: ["filename", "mimeType", "encoding", "maximumBytes"],
});
assert.equal(contract(fixture.download), true);
const filename = fixture.source.partKind.name.replace(/[^\p{L}\p{N}_-]/gu, "-").replace(/^-+|-+$/g, "");
const file = new File([JSON.stringify(fixture.wire)], `${filename}.puzzle-catalog.json`, { type: "application/json" });
assert.equal(file.name, fixture.download.filename);
const mediaType = new MIMEType(file.type);
assert.equal(mediaType.essence, fixture.download.mimeType);
assert.equal(mediaType.params.get("charset") ?? fixture.download.encoding, fixture.download.encoding);
assert.ok(file.size <= fixture.download.maximumBytes);
const decoded = JSON.parse(new TextDecoder(fixture.download.encoding, { fatal: true }).decode(await file.arrayBuffer()));
assert.deepEqual(decoded, fixture.wire);
console.log(`${file.name} matched the UTF-8 download contract and exact geometry fixture (${file.size} bytes)`);
