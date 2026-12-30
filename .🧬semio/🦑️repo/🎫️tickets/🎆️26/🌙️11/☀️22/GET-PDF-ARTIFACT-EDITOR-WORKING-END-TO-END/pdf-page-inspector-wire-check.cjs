const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const Ajv = require("ajv");

const rows = require("./pdf-page-inspector-wire-cases.json");
const schema = require("./pdf-page-inspector-wire.schema.json");
const checkShape = new Ajv({ strict: true }).compile(schema);
const max = 18446744073709551615n;
const documentLimit = 512;
const canonicalUnsigned = (value, limit) => BigInt(value).toString() === value && BigInt(value) <= limit;
const nativeChecks = [];
for (const { name, input, valid } of rows) {
    const { page, sourceInstance, sourceDocument, sourceRevision, sourceGeneration, sourceEpoch } = input;
    const accepted = checkShape(input)
        && Buffer.byteLength(sourceDocument, "utf8") <= documentLimit
        && canonicalUnsigned(sourceGeneration, max)
        && canonicalUnsigned(sourceEpoch, max - 1n);
    assert.equal(accepted, valid, name);
    if ("action" in input) continue;
    const numeric = value => typeof value === "number" ? "f64::from(" + JSON.stringify(value) + "f64)" : "f64::NAN";
    const string = value => typeof value === "string" ? JSON.stringify(value) : '""';
    const args = [numeric(page), numeric(sourceInstance), ...[sourceDocument, sourceRevision, sourceGeneration, sourceEpoch].map(string)];
    nativeChecks.push(`assert_eq!(authority_fields(${args.join(", ")}), ${valid}, ${JSON.stringify(name)});`);
}
const model = fs.readFileSync(path.join(__dirname, "pdf-page-inspector-wire-model.rs"), "utf8");
const tmp = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "pwire-"));
try {
    const bin = path.join(tmp, process.platform === "win32" ? "wire.exe" : "wire");
    const result = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", bin, "-"], {
        input: model + "\nfn main() {\n" + nativeChecks.join("\n") + "\n}\n", encoding: "utf8", timeout: 60000,
    });
    assert.equal(result.status, 0, result.stderr);
    const checked = spawnSync(bin, { encoding: "utf8", timeout: 3000 });
    assert.equal(checked.status, 0, checked.stderr);
    console.log(`${rows.length} Ajv/BigInt contract cases and ${nativeChecks.length} corresponding Rust scalar cases passed.`);
} finally {
    fs.rmSync(tmp, { recursive: true, force: true });
}
