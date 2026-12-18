import assert from "node:assert/strict";
import { realpathSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import Ajv from "ajv";
import policy from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧬️schema/🔣️.json" with { type: "json" };
import { nativeDiscoveryEvidence, readNativeDiscovery, readServingPublication } from "./serving-publication.mjs";

const sourceRoot = realpathSync(process.cwd());
const publicationRoot = realpathSync(import.meta.dirname);
const configuredCatalog = join(import.meta.dirname);
const serving = { version: 1, digest: "a".repeat(64), bytes: 42, nativePid: 89, catalog: { sourceDigest: "b".repeat(64), catalogRoot: publicationRoot } };
const proof = { version: 1, pid: 89, sourceRoot, catalogRoot: publicationRoot, requested: 75, loaded: 75, refused: 0 };
const prefix = "[semio-os-mcp] native-discovery ";
const line = value => prefix + JSON.stringify(value);
const matchingProof = candidates => nativeDiscoveryEvidence(serving, candidates, configuredCatalog, sourceRoot, 75);

test("native discovery and executable publication admit exact closed records", () => {
  const ajv = new Ajv({ strict: true });
  const validate = ajv.compile(policy.definitions.NativeDiscoveryRecord);
  assert(validate(proof));
  assert.deepEqual(readNativeDiscovery(line(proof)), proof);
  for (const bad of [{ ...proof, pid: 0 }, { ...proof, sourceRoot: "relative" }, { ...proof, loaded: -1 }, { ...proof, extra: true }]) {
    assert.equal(readNativeDiscovery(line(bad)), undefined);
  }
  assert.equal(readNativeDiscovery(prefix + " ".repeat(8192)), undefined);
  assert.deepEqual(readServingPublication("[semio-os-mcp] serving-publication " + JSON.stringify(serving)), serving);
});

test("coverage evidence requires the same serving process, exact source and every owner", () => {
  assert.deepEqual(matchingProof([{ ...proof, pid: 90 }, proof]), proof);
  for (const candidates of [[], [proof, proof], [{ ...proof, pid: 90 }], [{ ...proof, sourceRoot: publicationRoot }], [{ ...proof, catalogRoot: sourceRoot }], [{ ...proof, loaded: 74, refused: 1 }], [{ ...proof, requested: 0, loaded: 0 }]]) {
    assert.throws(() => matchingProof(candidates), /native discovery/u);
  }
});
