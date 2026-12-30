import { strict as assert } from "node:assert";
import { basename, dirname, isAbsolute, resolve, sep } from "node:path";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, realpath, readFile } from "node:fs/promises";

export const guestLawTestName = "component_group_lifecycle_tests::a_component_group_loads_reloads_and_unloads_while_a_document_stays_open";

/** 🧪️ Requires the selected lifecycle law itself to have executed and passed. */
export function requireGuestLawEvidence(lines: readonly string[]): void {
  assert.equal(lines.filter(line => line === `test ${guestLawTestName} ... ok`).length, 1, "Expected one passing guest lifecycle test");
  const summaries = lines.filter(line => line.startsWith("test result: "));
  assert.equal(summaries.length, 1, "Expected one guest test summary");
  assert.match(summaries[0]!, /^test result: ok\. 1 passed; 0 failed;/);
}

/** 🔐️ Hashes the exact artifact bytes. */
export async function digest(path: string): Promise<string> {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path)) hash.update(chunk);
  return hash.digest("hex");
}

/** 📦️ Requires six release outputs from the observed invocation in the held lane. */
export async function validateRelease(capturePath: string, held: {status: number; target: string; capture: string}, expected: string[]): Promise<string> {
  assert.equal(held.status, 0);
  assert.equal(resolve(held.capture), resolve(capturePath));
  assert.equal(expected.length, 6);
  assert.equal(new Set(expected).size, 6);
  assert(expected.every(name => basename(name) === name && name.endsWith(".wasm")));
  const capture = JSON.parse(await readFile(capturePath, "utf8"));
  assert.equal(capture.schema, "semio.cargo.capture/v1");
  assert.equal(capture.version, 1);
  assert.equal(capture.exit.status, 0);
  assert.equal(capture.exit.capacity, "none");
  assert.equal(capture.exit.signal, null);
  assert(capture.observation && capture.receipt);
  assert.equal(capture.command[0], "build");
  const argument = (key: string) => capture.command.flatMap((v: string, i: number) => v === key ? [capture.command[i + 1]] : []);
  assert.deepEqual(argument("--target"), ["wasm32-wasip2"]);
  assert.deepEqual(argument("--profile"), ["release"]);
  assert.deepEqual(argument("-p").toSorted(), expected.map(name => name.slice(0, -5).replaceAll("_", "-")).toSorted());
  const receiptPath = resolve(capture.receipt.path);
  assert.equal(receiptPath, resolve(capturePath + ".receipt.json"));
  assert.match(capture.receipt.sha256, /^[0-9a-f]{64}$/);
  const receiptBytes = await readFile(receiptPath);
  assert.equal(createHash("sha256").update(receiptBytes).digest("hex"), capture.receipt.sha256);
  const receipt = JSON.parse(receiptBytes.toString("utf8"));
  assert.equal(receipt.schema, "semio.cargo.provenance-receipt/v1");
  assert.equal(receipt.status, 0);
  assert.equal(receipt.cancelled, false);
  assert(Array.isArray(receipt.strings) && Array.isArray(receipt.units));
  const root = await realpath(held.target);
  const paths: string[] = [];
  for (const name of expected) {
    const matches = receipt.units.flatMap((unit: any) => (unit.artifacts ?? []).flatMap((artifact: any) => {
      const path = receipt.strings[artifact.path];
      return typeof path === "string" && basename(path) === name && unit.message?.target?.name === name.slice(0, -5) && unit.message?.filenames?.includes(path) ? [{ path, hash: artifact.sha256 }] : [];
    }));
    assert.equal(matches.length, 1, name + " requires exactly one observed artifact");
    const { path, hash } = matches[0];
    assert(isAbsolute(path));
    assert.match(hash, /^[0-9a-f]{64}$/);
    const physical = await realpath(path);
    assert(physical.startsWith(root + sep), name + " is outside the held target");
    assert((await lstat(path)).isFile());
    assert.equal(await digest(path), hash, name + " differs from its receipt");
    paths.push(physical);
  }
  assert.equal(new Set(paths.map(dirname)).size, 1, "artifacts must share one output directory");
  return dirname(paths[0]);
}
