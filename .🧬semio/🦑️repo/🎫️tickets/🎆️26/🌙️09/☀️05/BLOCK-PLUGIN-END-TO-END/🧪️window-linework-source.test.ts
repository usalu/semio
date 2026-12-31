import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { verifyWindowBrepLines } from "./🧪️brep-window-linework-oracle.mjs";
const bytes = readFileSync(new URL("./🗑️generated/window-owner-0.glb", import.meta.url));
const carrier = readFileSync(new URL("./🗑️generated/pinned-Window.sbrep", import.meta.url));
const jsonEnd = 20 + bytes.readUInt32LE(12);
const manifest = JSON.parse(bytes.toString("utf8", 20, jsonEnd));
const binary = jsonEnd + 8;
test("accepts the source-bound 24-edge Window owner output", () => {
  expect(() => verifyWindowBrepLines(bytes, manifest, binary, carrier)).not.toThrow();
});
test("refuses changed source, missing attachment, duplicate id and changed endpoint", () => {
  const wrong = Buffer.from(carrier); wrong[wrong.length - 1] ^= 1;
  expect(() => verifyWindowBrepLines(bytes, manifest, binary, wrong)).toThrow();
  const absent = structuredClone(manifest); delete absent.extensions.SEMIO_brep_topology;
  expect(() => verifyWindowBrepLines(bytes, absent, binary, carrier)).toThrow();
  const view = manifest.bufferViews[manifest.extensions.SEMIO_brep_topology.bufferView];
  const first = binary + (view.byteOffset ?? 0), last = first + view.byteLength;
  const repeated = Buffer.from(bytes), duplicate = repeated.indexOf('"edge-1"', first);
  expect(duplicate).toBeGreaterThanOrEqual(first); expect(duplicate).toBeLessThan(last);
  repeated[duplicate + '"edge-'.length] = '0'.charCodeAt(0);
  expect(() => verifyWindowBrepLines(repeated, manifest, binary, carrier)).toThrow();
  const shifted = Buffer.from(bytes), token = shifted.indexOf('"origin":[', first) + '"origin":['.length;
  expect(token).toBeGreaterThan(first); expect(shifted[token]).toBe('0'.charCodeAt(0));
  shifted[token] = '1'.charCodeAt(0);
  expect(() => verifyWindowBrepLines(shifted, manifest, binary, carrier)).toThrow();
});
