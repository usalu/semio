import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";
import { blake3 } from "@noble/hashes/blake3.js";

const suites = [
  ["ifc_round_trip", [
    "the_official_ifc4_samples_import_and_export_with_the_contract_entity_counts",
    "the_ifc4_codec_refuses_an_ifc2x3_file",
  ]],
  ["registered_surfaces", [
    "the_assembly_registers_the_apps_of_the_committed_descriptor",
    "every_registered_dialect_has_exactly_one_editor_and_one_viewer",
    "the_assembly_registers_the_ifc_and_bcf_standards_of_the_building_artifacts",
    "the_hosted_kinds_and_activations_match_the_committed_descriptor",
  ]],
];

const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const b3 = bytes => Buffer.from(blake3(bytes)).toString("hex");
const ticket = dirname(fileURLToPath(import.meta.url));
const [heldArgument, captureArgument, logArgument] = process.argv.slice(2);
assert(heldArgument, "Verified snapshot directory required");
const held = resolve(heldArgument);
const pins = JSON.parse(await readFile(resolve(ticket, "bim-replacement-source-pins.json"), "utf8"));
assert.equal(pins.length, 4);
const reference = await Promise.all(pins.map(async ([path, expected]) => {
  const bytes = await readFile(resolve(held, path));
  assert.equal(sha(bytes), expected, path);
  return { path, sha256: expected, blake3: b3(bytes), length: bytes.length };
}));

assert.equal(b3(Buffer.from("abc")), "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85");
if (!captureArgument && !logArgument) {
  console.log(JSON.stringify({ reference, state: "reference-verified" }, null, 2));
} else {
  assert(captureArgument && logArgument, "Both capture and exact run log required");
  const capturePath = resolve(captureArgument);
  const capture = JSON.parse(await readFile(capturePath, "utf8"));
  assert.equal(capture.schema, "semio.cargo.capture/v1");
  assert.equal(capture.exit.status, 0);
  assert.equal(capture.exit.signal, null);
  const receiptPath = capturePath + ".receipt.json";
  assert.equal(resolve(capture.receipt.path), receiptPath);
  const receiptBytes = await readFile(receiptPath);
  assert.equal(sha(receiptBytes), capture.receipt.sha256);

  const decodePath = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
  const { decodeCargoProvenanceV1, cargoDepInfoChecksumsV1 } = await import(pathToFileURL(resolve(held, decodePath)).href);
  const receipt = decodeCargoProvenanceV1(receiptBytes.toString("utf8"));
  assert.equal(receipt.status, 0);
  assert.equal(receipt.cancelled, false);
  assert.equal(resolve(receipt.cwd), process.cwd());
  assert.deepEqual(receipt.args, capture.command);
  assert(capture.command.some((arg, index) => arg === "-p" && capture.command[index + 1] === "semio-hub-stdio-bim"));
  assert.deepEqual(capture.command.flatMap((arg, index) => arg === "--test" ? [capture.command[index + 1]] : []), suites.map(([name]) => name));

  const actual = [];
  let active;
  for await (const line of createInterface({ input: createReadStream(logArgument), crlfDelay: Infinity })) {
    const running = line.match(/^\s*Running\s.+\((?:[^)]*[/\\])?(ifc_round_trip|registered_surfaces)(?:-[a-f0-9]+)?(?:\.exe)?\)\s*$/u);
    if (running) active = { suite: running[1], passed: [] };
    const success = line.match(/^test ([a-z0-9_]+) \.\.\. ok\s*$/u);
    if (active && success) active.passed.push(success[1]);
    const result = line.match(/^test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out/u);
    if (active && result) {
      assert.equal(Number(result[1]), active.passed.length);
      actual.push({ ...active, passed: active.passed.sort() });
      active = undefined;
    }
  }
  assert.deepEqual(actual, suites.map(([suite, passed]) => ({ suite, passed: [...passed].sort() })));

  const facts = new Map(reference.map(row => [resolve(receipt.cwd, row.path), { ...row, observed: [], matched: [], conflicts: [] }]));
  for (const unit of receipt.units) {
    for (const input of unit.inputs) {
      const row = facts.get(resolve(input.path));
      if (row && input.sha256) row.observed.push(input.sha256);
    }
    for (const dep of unit.depInfo) {
      const matching = dep.checksums.filter(checksum => facts.has(resolve(dep.baseDirectory ?? receipt.cwd, checksum.path)));
      if (!matching.length || !dep.baseDirectory || !unit.artifacts.some(artifact => artifact.sha256)) continue;
      const bytes = await readFile(dep.path).catch(() => undefined);
      if (!bytes || sha(bytes) !== dep.sha256) continue;
      assert.deepEqual(cargoDepInfoChecksumsV1(bytes.toString("utf8")), dep.checksums);
      for (const checksum of matching) {
        const row = facts.get(resolve(dep.baseDirectory, checksum.path));
        const witness = { unit: unit.message.package_id, depInfo: dep.path };
        if (row.blake3 === checksum.blake3 && row.length === checksum.length) row.matched.push(witness);
        else row.conflicts.push(witness);
      }
    }
  }
  const sources = [...facts.values()].map(({ path, sha256, observed, matched, conflicts }) => ({
    path, sha256, observerMatches: observed.filter(value => value === sha256).length, matched, conflicts,
    state: conflicts.length || observed.some(value => value !== sha256) ? "conflict" : matched.length ? "compiler-checksum" : observed.length ? "observed-after-build" : "missing",
  }));
  console.log(JSON.stringify({ tests: actual, sourceRoot: receipt.cwd, sources }, null, 2));
  if (sources.some(row => row.state !== "compiler-checksum")) process.exitCode = 2;
}
