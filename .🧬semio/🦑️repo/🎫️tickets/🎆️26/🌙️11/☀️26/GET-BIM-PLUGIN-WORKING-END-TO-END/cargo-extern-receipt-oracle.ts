import assert from "node:assert/strict";
import { basename, dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";

const [stagePath, sourcePath, schemaPath] = process.argv.slice(2);
const source = resolve(sourcePath);
const stagedSource = join(stagePath, "tree", sourcePath);
const stagedSchema = join(stagePath, "tree", schemaPath);
const escaped = source.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
Bun.plugin({ name: "exact staged receipt owner", setup(build) {
  build.onLoad({ filter: new RegExp("^" + escaped + "$", "u") }, async ({ path }) => {
    assert.equal(path, source);
    return { contents: await Bun.file(stagedSource).text(), loader: "ts" };
  });
} });

const { cargoUnitLeafV1, decodeCargoProvenanceV1, encodeCargoProvenanceV1 } = await import(pathToFileURL(source).href);
const admit = new Ajv({ strict: true }).compile(await Bun.file(stagedSchema).json());
const fixture = await Bun.file(join(dirname(source), "🧪️tests", "🧫️fixtures", basename(schemaPath))).json();
const observation = fixture.cases.find(row => row.name === "units-share-paths-inputs-and-checksums").observation;
const original = observation.units[0];
const sourceRoot = { repository: observation.cwd, build: observation.buildDirectory, cargoHome: observation.cwd };
const artifact = { name: "value_derive", path: observation.buildDirectory + "/host/libvalue_derive.dylib", sha256: "a".repeat(64) };
const alias = { ...artifact, name: "derived_codec" };
const ordered = [artifact, alias, artifact];
const unit = { ...original, externs: ordered };
const document = JSON.parse(await encodeCargoProvenanceV1({ ...observation, units: [unit, observation.units[1]] }));
assert.ok(admit(document), JSON.stringify(admit.errors));
assert.deepEqual(decodeCargoProvenanceV1(JSON.stringify(document)).units[0].externs, ordered);
assert.ok(!Object.hasOwn(document.units[1], "externs"));
assert.notEqual(cargoUnitLeafV1(unit, sourceRoot), cargoUnitLeafV1({ ...original, externs: [alias, artifact, artifact] }, sourceRoot));
assert.notEqual(cargoUnitLeafV1(original, sourceRoot), cargoUnitLeafV1({ ...original, externs: [] }, sourceRoot));
const badDigest = structuredClone(document);
badDigest.units[0].externs[0].sha256 = "truncated";
assert.equal(admit(badDigest), false);
assert.throws(() => decodeCargoProvenanceV1(JSON.stringify(badDigest)), /extern digest/);
const badPath = structuredClone(document);
badPath.units[0].externs[0].path = document.strings.length;
assert.throws(() => decodeCargoProvenanceV1(JSON.stringify(badPath)), /extern path/);
console.log("Cargo receipt extern round-trip, ordered digest and malformed evidence controls passed");

const leafVectors = await Bun.file(join(import.meta.dir, "cargo-extern-leaf-vectors.json")).json();
const [first, second, third] = leafVectors.externs;
const leafUnit = { inputs: [], artifacts: [] };
for (const [label, rows] of Object.entries({ missing: undefined, empty: [], ordered: [first, second, third], reordered: [second, first, third] })) {
  assert.equal(cargoUnitLeafV1({ ...leafUnit, externs: rows }, leafVectors.roots), leafVectors.expected[label], label);
}
console.log("Cargo receipt canonical digest agrees with all four independent Python vectors");
