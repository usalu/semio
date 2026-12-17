/** 🩹️ Contract: the reduced-memory wasm-bindgen is the locked generator built with two exact walrus replacements; a drifted source, a stale stamp or a changed patch never pass as ready. The corpus is checked against a standard-library Python oracle.
 * @see ../🟦️.ts
 * @see ../🔣️.json */
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { expect, test } from "bun:test";
import { requireTestToolV1 } from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import corpus from "./🔣️.json";
import patch from "../🔣️.json";
import { reducedMemoryLockV1, reducedMemoryManifestV1, reducedMemoryReadyV1, reducedMemoryStampPathV1, reducedMemoryStampV1, reducedMemoryWalrusSourceV1 } from "../🟦️.ts";

const here = (name: string): string => fileURLToPath(new URL(name, import.meta.url));

test("the replacements turn the walrus source into the corpus result and drift is refused", () => {
  expect(reducedMemoryWalrusSourceV1(corpus.source.input)).toBe(corpus.source.expected);
  expect(() => reducedMemoryWalrusSourceV1(corpus.source.drifted)).toThrow();
});

test("the lock loses source and checksum of walrus only and the manifest gains the path patch", () => {
  expect(reducedMemoryLockV1(corpus.lock.input)).toBe(corpus.lock.expected);
  expect(reducedMemoryManifestV1(corpus.manifest.input, corpus.manifest.directory)).toBe(corpus.manifest.expected);
});

test("the stamp names the version and fails a stale or missing stamp", () => {
  const stamp = reducedMemoryStampV1(corpus.stamp.version);
  expect(stamp.startsWith(corpus.stamp.expectedPrefix)).toBe(true);
  expect(reducedMemoryStampPathV1("/h/bin/wasm-bindgen")).toBe("/h/bin/wasm-bindgen.reduced-memory");
  expect(reducedMemoryReadyV1("/h/bin/wasm-bindgen", "0.2.129", { read: () => stamp })).toBe(true);
  expect(reducedMemoryReadyV1("/h/bin/wasm-bindgen", "0.2.129", { read: () => stamp.replace("0.27.2", "0.27.3") })).toBe(false);
  expect(reducedMemoryReadyV1("/h/bin/wasm-bindgen", "0.2.129", { read: () => undefined })).toBe(false);
});

test("the standard-library Python oracle produces the same texts", () => {
  const python = requireTestToolV1("python");
  const result = spawnSync(python, ["-I", here("🐍️.py"), here("🔣️.json"), here("../🔣️.json")], { encoding: "utf8" });
  expect(result.status).toBe(0);
  const oracle = JSON.parse(result.stdout) as Record<string, string>;
  expect(oracle.source).toBe(reducedMemoryWalrusSourceV1(corpus.source.input));
  expect(oracle.lock).toBe(reducedMemoryLockV1(corpus.lock.input));
  expect(oracle.manifest).toBe(reducedMemoryManifestV1(corpus.manifest.input, corpus.manifest.directory));
  expect(patch.walrus.replacements.length).toBe(2);
});
