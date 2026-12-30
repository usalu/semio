import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { zipSync } from "fflate";
import { applyZipLocalization } from "./ifc-zip-localization-overlay.mjs";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const result = applyZipLocalization(readFileSync(root + "/ifc-zip.ts", "utf8"), readFileSync(root + "/app.ts", "utf8"));
Bun.plugin({ name: "ifc-zip-overlay-proof", setup(builder) {
  builder.onLoad({ filter: /\/🧪️prototype\/ifc-zip\.ts$/ }, () => ({ contents: result.zip, loader: "ts" }));
} });
const { IfcZipError, ifcZipEnglish, unwrapIfcFile, writeIfcZip } = await import(pathToFileURL(root + "/ifc-zip.ts").href);
assert.equal(Object.keys(ifcZipEnglish).length, 28);
assert.equal(new IfcZipError("filename_bom").message, "IFCZIP filename starts with U+FEFF");
const bytes = zipSync({ "model.ifc": new TextEncoder().encode("ISO-10303-21;".repeat(200)) }, { level: 6 });
const old = globalThis.DecompressionStream;
(globalThis as any).DecompressionStream = class { constructor() { throw Error("sensitive host decompression message"); } };
try {
  await assert.rejects(unwrapIfcFile(new Blob([bytes]), "model.ifczip", {}), (error: unknown) => error instanceof IfcZipError && error.reason === "unexpected" && error.message === "IFCZIP could not process archive");
} finally { globalThis.DecompressionStream = old; }
const probe = new Blob(["1234"]);
Object.defineProperty(probe, "slice", { value: () => { throw Error("sensitive host probe message"); } });
await assert.rejects(unwrapIfcFile(probe, "model.ifczip", {}), (error: unknown) => error instanceof IfcZipError && error.reason === "unexpected" && error.message === "IFCZIP could not process archive");
class BrokenBlob extends Blob { stream(): ReadableStream<Uint8Array<ArrayBuffer>> { throw Error("sensitive host stream message"); } }
await assert.rejects(writeIfcZip(new BrokenBlob(["abc"]), "model.ifc"), (error: unknown) => error instanceof IfcZipError && error.reason === "unexpected" && error.message === "IFCZIP could not process archive");
const controller = new AbortController(), reason = Error("cancel"); controller.abort(reason);
await assert.rejects(writeIfcZip(new Blob(["abc"]), "model.ifc", { signal: controller.signal }), (error: unknown) => error === reason);
console.log(JSON.stringify({ knownReasons: 27, unknownBounded: true, importAndExport: true, cancellationIdentity: true }));
