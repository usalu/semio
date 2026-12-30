import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { unzipSync } from "fflate";
import { validateBytes } from "gltf-validator";

const [directPath, archivePath, versionPath] = process.argv.slice(2);
const bytes = (payload) => Buffer.from(payload.split(",")[1], "base64");
const direct = JSON.parse(await readFile(directPath, "utf8"));
for (const test of direct) {
  const { issues } = await validateBytes(bytes(test.payload), { uri: test.name, format: "glb" });
  assert.ok(issues.numErrors || issues.messages.some(({ code }) => code === "BUFFER_GLB_CHUNK_TOO_BIG"), test.name);
}
const archive = JSON.parse(await readFile(archivePath, "utf8"));
const bom = archive.cases.find(({ name }) => name === "utf8-bom.zip");
const roots = unzipSync(bytes(bom.payload));
assert.deepEqual(Object.keys(roots), ["model.gltf"]);
const input = roots["model.gltf"];
assert.equal(input.length, bom.expandedBytes);
assert.deepEqual([...input.subarray(0, 3)], [239, 187, 191]);
assert.equal(JSON.parse(new TextDecoder().decode(input)).asset.version, "2.0");
console.log(`Khronos refused ${direct.length} malformed BIN layouts and FFlate decoded the BOM archive root.`);

const versions = JSON.parse(await readFile(versionPath, "utf8"));
const parseVersion = (text) => {
  const match = /^([0-9]+)\.([0-9]+)$/.exec(text);
  return match && match[0] === text ? [BigInt(match[1]), BigInt(match[2])] : null;
};
for (const test of versions) {
  const target = parseVersion(test.prefix.repeat(test.repeat) + test.suffix);
  const minimum = test.minimum === undefined ? undefined : parseVersion(test.minimum);
  const accepted = target !== null && (minimum === undefined
    ? target[0] === 2n
    : minimum !== null && minimum[0] === 2n && minimum[1] === 0n && target[0] >= minimum[0]);
  assert.equal(accepted, test.accept, test.name);
  const asset = { version: test.prefix.repeat(test.repeat) + test.suffix };
  if (test.minimum !== undefined) asset.minVersion = test.minimum;
  const { issues } = await validateBytes(Buffer.from(JSON.stringify({ asset })), { format: "gltf" });
  assert.deepEqual(issues.messages.map(({ code }) => code).sort(), [...test.validatorCodes].sort(), test.name);
}
console.log("Independent version grammar and version comparison matched the fixture.");
