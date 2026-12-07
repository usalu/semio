/** 🧬 Compares native version vectors with the authored ECMAScript regex and Ajv. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const [workspace, ajv] = process.argv.slice(2);
const setup = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧰️tool-setup");
const json = path => JSON.parse(readFileSync(join(setup, path), "utf8"));
const table = json("🔣️.json");
const cases = json("📋️report/🧪️tests/native-version.json");
const policy = json("📋️report/🧬️schema/🔣️.json").definitions.NativeVersion.const;
const { default: Ajv } = await import(pathToFileURL(ajv).href);
const valid = new Ajv({ strict: false }).compile({
  type: "object", required: ["probes", "requests", "selected", "listed", "bazelDistributions", "binaryenDistributions"],
  properties: { probes: {type:"array", items: {
    type:"object", required:["id","output","found"],
    properties:{id:{type:"string"},output:{type:"string"},found:{type:["string","null"]}}
  }}, listed: {type:"array", items: {
    type:"object", required:["pin","output","found"],additionalProperties:false,
    properties:{pin:{type:"string"},output:{type:"string"},found:{type:["string","null"]}}
  }}, bazelDistributions: {$ref:"#/definitions/distributions"}, binaryenDistributions: {$ref:"#/definitions/distributions"}},
  definitions: {distributions: {type:"array", items: {
    type:"object", required:["host","sha256"],additionalProperties:false,
    properties:{host:{type:"string"},sha256:{anyOf:[{type:"string",pattern:"^[a-f0-9]{64}$"},{type:"null"}]}}
  }}}
});
assert.ok(valid(cases), JSON.stringify(valid.errors));
const selected = table.tools.filter(row => {
  const [locator] = row.locate, runtime = policy.runtimeProbe;
  if (row.id === "chromium") {
    return row.probe.mode === "hook" && row.probe.arguments.length === 0 && row.probe.pattern === "" &&
      row.pin.format === "rows" && row.pin.from === runtime.chromium.registryOwner &&
      row.locate.length === 1 && JSON.stringify(locator) === JSON.stringify(runtime.chromium.locator);
  }
  if (row.id === "micromamba") {
    const digest = runtime.packaged.micromamba;
    return row.probe.mode === "hook" && row.probe.arguments.length === 0 && row.probe.pattern === "" &&
      row.pin.format === policy.pinFormat && row.pin.pointer === digest.pinPointer &&
      row.locate.length === 1 && JSON.stringify(locator) === JSON.stringify(digest.locator) &&
      row.setup.verify.length === 1 && row.setup.verify[0] === digest.verifyArgument;
  }
  if (row.id === "tectonic") {
    const print = runtime.printToolchain;
    return row.probe.mode === "hook" && row.probe.arguments.length === 0 && row.probe.pattern === "" &&
      row.pin.format === policy.pinFormat && row.pin.pointer === print.pinPointer &&
      row.locate.length === 1 && JSON.stringify(locator) === JSON.stringify(print.locator) &&
      row.setup.verify.length === 1 && row.setup.verify[0] === print.verifyArgument;
  }
  if (row.id === "node-native-core") {
    const addon = runtime.nodeAddon;
    return row.probe.mode === "hook" && row.probe.arguments.length === 0 && row.probe.pattern === "" &&
      row.pin.format === "regex" && row.locate.length === 1 && JSON.stringify(locator) === JSON.stringify(addon.locator) &&
      row.setup.verify.length === 1 && row.setup.verify[0] === addon.verifyArgument;
  }
  if (row.id === "dotnet") return row.pin.format === policy.pinFormat && row.pin.pointer === runtime.dotnet.pinPointer &&
    JSON.stringify(row.probe) === JSON.stringify(runtime.dotnet.probe) && JSON.stringify(row.locate) === JSON.stringify(runtime.dotnet.locators);
  if (row.probe.mode !== "version" || !(row.probe.pattern === runtime.packaged[row.id]?.pattern ||
    [policy.versionCapture, runtime.rustup.nightlyCapture].some(capture => row.probe.pattern.endsWith(capture)))) return false;
  if (row.id === "rustup" || row.id === "rust") return row.locate.length === 1 &&
    Object.entries(runtime.rustup.locator).every(([key, value]) => JSON.stringify(locator[key]) === JSON.stringify(value)) &&
    (row.id === "rustup" ? row.pin.format === runtime.rustup.managerPinFormat :
      row.pin.format === runtime.rustup.toolchainPinFormat && row.pin.pattern === runtime.rustup.channelPattern);
  if (locator.family === "cargo") {
    const cargo = runtime.cargoInstalled, lock = cargo.lock;
    return row.locate.length === 2 && locator.executable === row.id &&
      JSON.stringify(row.locate[1]) === JSON.stringify({kind:"path",names:[row.id],directories:["~/.cargo/bin"]}) &&
      (cargo.literal.includes(row.id) ? row.pin.format === "value" :
        row.id === lock.id && row.pin.format === "regex" && row.pin.file === lock.file &&
        row.pin.pattern === lock.pattern && row.pin.flags === lock.flags);
  }
  const packaged = runtime.packaged[row.id];
  if (packaged) return row.pin.format === policy.pinFormat && row.pin.pointer === packaged.pinPointer &&
    row.locate.length === 1 && JSON.stringify(locator) === JSON.stringify(packaged.locator) &&
    (!packaged.pattern || row.probe.pattern === packaged.pattern);
  if (row.id === "bun") return row.pin.format === runtime.bun.pinFormat &&
    row.locate.length === 1 && Object.entries(runtime.bun.locator).every(([key, value]) => locator[key] === value);
  if (row.id === "node") return row.pin.format === runtime.node.pinFormat &&
    row.locate.map(entry => entry.kind).join(";") === runtime.node.locatorKinds.join(";");
  return row.pin.format === policy.pinFormat && row.locate.length === 1
    && (locator.kind === policy.interpreter.kind ||
        (Object.entries(policy.locator).every(([key, value]) => locator[key] === value)
            && locator.tool === row.id));
});
assert.deepEqual(selected.map(row => row.id), cases.selected);
for (const vector of cases.probes) {
  const pattern = selected.find(row => row.id === vector.id).probe.pattern;
  assert.equal(new RegExp(pattern, "mu").exec(vector.output)?.[1] ?? null, vector.found, vector.id);
}
for (const [tool, vectors] of [["bazel", cases.bazelDistributions], ["wasm-opt", cases.binaryenDistributions]]) {
  const packaged = policy.runtimeProbe.packaged[tool];
  const row = selected.find(row => row.id === tool);
  const release = JSON.parse(readFileSync(join(workspace, row.pin.file), "utf8"));
  const releases = packaged.distributions.split("/").slice(1).reduce((value, part) => value[part], release);
  for (const vector of vectors) {
    const match = releases.find(row => row.platform + "-" + row[packaged.architecture] === vector.host);
    assert.equal(match?.sha256 ?? null, vector.sha256, vector.host);
  }
}
for (const vector of cases.micromambaDigest) {
  const valid = vector.payload !== null && Buffer.byteLength(vector.payload) === vector.bytes &&
    createHash("sha256").update(vector.payload).digest("hex") === vector.sha256;
  assert.equal(valid, vector.valid);
}
const listedPattern = selected.find(row => row.id === "dotnet").probe.pattern;
for (const vector of cases.listed) {
  const escaped = [...vector.pin].map(character => ".*+?^${}()|[]\\".includes(character) ? "\\" + character : character).join("");
  assert.equal(new RegExp(listedPattern.replace("{pin}", escaped), "mu").exec(vector.output)?.[1] ?? null, vector.found, JSON.stringify(vector));
}
assert.equal(cases.interpreterOrder.names.toSorted().at(-1), cases.interpreterOrder.highest);
for (const vector of cases.runtimePins) {
  const rule = selected.find(row => row.id === vector.id).pin;
  let found = null;
  if (rule.format === "value") found = rule.value;
  else if (rule.format === "regex") found = new RegExp(rule.pattern, rule.flags).exec(vector.source)?.[1] ?? null;
  else {
    const rows = rule.pointer.split("/").slice(1).reduce((value, part) => value[part], JSON.parse(vector.source));
    const match = rows.find(row => Object.entries(rule.where).every(([part, expected]) => String(row[part]) === expected));
    if (typeof match?.[rule.field] === "string") found = match[rule.field];
  }
  assert.equal(found, vector.pin, vector.id);
}
console.log(JSON.stringify({versionPatterns:cases.probes.length, listedPatterns:cases.listed.length, nativeRows:selected.length, bazelDistributions:cases.bazelDistributions.length, binaryenDistributions:cases.binaryenDistributions.length, micromambaDigest:cases.micromambaDigest.length, interpreterSort:true, runtimePins:cases.runtimePins.length}));
