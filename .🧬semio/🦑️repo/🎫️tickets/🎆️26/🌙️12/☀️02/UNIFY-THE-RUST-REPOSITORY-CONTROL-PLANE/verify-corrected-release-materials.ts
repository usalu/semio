/** 🔗 Confirms selected release inputs agree with the physical sealed Source index. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const [source, expectedDigest, output, additionalRoster] = process.argv.slice(2);
assert(source && /^[a-f0-9]{64}$/.test(expectedDigest ?? "") && output);
const ticket = dirname(import.meta.path);
const generated = join(ticket, "🗑️generated/routes");
const root = resolve(source);
const receipt = JSON.parse(readFileSync(join(root, ".snapshot.json"), "utf8"));
assert.equal(receipt.origin, process.cwd());
assert.equal(receipt.digest, expectedDigest);
const prior = JSON.parse(readFileSync(join(generated, "limits-namespace-corrected-seal.json"), "utf8"));
const focused = JSON.parse(readFileSync(join(generated, "capacity-request-admission-live-material.json"), "utf8"))["."];
const focusedMaterials = Object.fromEntries(Object.entries(focused).map(([path, row]: [string, any]) => [path, row.sha256]));
const handoff = {
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚪️entrypoint/🦀️.rs": "8562411aa9a11f779316831cbddbfd43df35e2c26249720f737bd560847006c8",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🦀️.rs": "ea303805838b988741347f48ba74edb297719521cae41e2dbb17fd457a2d4c2f"
};
const cargoStructuredCounts = {
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🟦️.ts": "0013779355c6c33e2ff09acfbf18e663bbe25b0ecad1823f1400b394b7b91bfd",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🔣️.json": "707e13f17ba5dd55f6078227cfc965c8da9f1097ca61abdb852abcab83c6f5fb",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/counts.rs": "7b9b8d8b571d37e21e27440e08a5ef560df601f72217035965adf50f20ab2b98",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/native.ts": "ede63e866767969c1ebcd2323b8a3eab3d28cf3650317a7c857c8b75e52541bb",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🦀️.rs": "91f93fa0e09f0337394cc7c8ae586b76169bfa7062b7acba049c3e0a33346fee",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🦀️cargo-phases/🧪️tests.rs": "1e8df5ea2b09f9a06bf8fb39917d655f8bce92dbb2fed38c6dfdd680f90fb8ba"
};
const previousMaterials = Object.fromEntries(Object.entries(prior.results).map(([path, row]: [string, any]) => [path, row.physical]));
const snapshotEntry = {"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts":"bd306df1c02e69d36e6db1244e51fe1298101087d087c01d4048e25129da2b03"};
const cargoRunnerSelection = {
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🟦️.ts": "5367b217042d60ee23d1aad91d6834dd412345e96e08b59296575eecffe97531",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🧫️fixtures/🔣️.json": "d270a8103e89af434b086854389383ecda5367064ccbec528803c69363b88490"
};
const additionalMaterials = additionalRoster ? JSON.parse(readFileSync(additionalRoster, "utf8")) : {};
const expected = { ...previousMaterials, ...focusedMaterials, ...handoff, ...cargoStructuredCounts, ...snapshotEntry, ...cargoRunnerSelection, ...additionalMaterials };
const indexed = new Map<string, string>();
const rows = readFileSync(join(root, ".snapshot.rows"));
assert.equal(createHash("sha256").update(rows).digest("hex"), expectedDigest);
for (const row of rows.toString("utf8").split("\n")) {
    const [kind, path, digest] = row.split("\t");
    if (kind === "f" && Object.hasOwn(expected, path)) indexed.set(path, digest);
}
const results = Object.fromEntries(Object.entries(expected).map(([path, digest]) => {
    const file = join(root, path);
    const physical = existsSync(file) ? createHash("sha256").update(readFileSync(file)).digest("hex") : null;
    const source = indexed.get(path) ?? null;
    assert.equal(physical, source, path);
    return [path, { physical, expected: digest, expectedMatch: physical === digest }];
}));
writeFileSync(output, JSON.stringify({ root, receipt, results }, null, 2) + "\n");
console.log(JSON.stringify({ root, digest: receipt.digest, files: receipt.files, verified: Object.keys(results).length,
    changedSinceExpected: Object.entries(results).filter(([, row]) => !row.expectedMatch).map(([path, row]) => ({ path, ...row })) }, null, 2));
