/** 🧪️ Exercises the archive viewer scenario and receipt against independent host fixtures. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, writeFileSync, unlinkSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { dirname, join, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

const dir = dirname(fileURLToPath(import.meta.url));
const runner = readFileSync(join(dir, "verify-process-firefox-bidi.ts"), "utf8");
const init = runner.slice(runner.indexOf("const scenarioName ="), runner.indexOf("const port =")).replaceAll("import.meta.dir", "dir");
const capture = Function("process", "readFileSync", "join", "createHash", "dir", init + "return {scenarioText,scenarioSha256};");
const run = env => capture({env}, readFileSync, join, createHash, dir);
const name = "process-actions-viewer.json";
const expected = readFileSync(join(dir, name), "utf8").replace(/\n+$/, "");
const {scenarioText, scenarioSha256} = run({SCENARIO: name, STEPS: "[]"});
assert.equal(scenarioText, expected);
assert.equal(scenarioSha256, createHash("sha256").update(expected).digest("hex"));
assert.equal(run({STEPS: "[]"}).scenarioText, "[]");
assert.throws(() => run({SCENARIO: "../process-actions-viewer.json"}), /Invalid browser scenario/);
assert.throws(() => run({SCENARIO: "🗑️generated/../process-actions-viewer.json"}), /Invalid browser scenario/);
const generatedName = `🗑️generated/test-generated-browser-scenario-${process.pid}.json`;
const generatedPath = join(dir, generatedName);
mkdirSync(dirname(generatedPath), {recursive:true});
writeFileSync(generatedPath, '[{"name":"generated focused step"}]\n', {flag:"wx"});
let generated;
try {
    generated = run({SCENARIO: generatedName, STEPS: "[]"});
} finally {
    unlinkSync(generatedPath);
}
assert.equal(generated.scenarioText, '[{"name":"generated focused step"}]');
assert.equal(generated.scenarioSha256, createHash("sha256").update(generated.scenarioText).digest("hex"));

const validation = runner.slice(runner.indexOf("const scenario:"), runner.indexOf("const startedAt"));
const readSteps = Function("scenarioText", `${stripTypeScriptTypes(validation)}\nreturn scenario;`);
let scenarioCount = 0;
let stepCount = 0;
for (const filename of readdirSync(dir).filter(name => /^process-actions-.*\.json$/.test(name))) {
    stepCount += readSteps(readFileSync(join(dir, filename), "utf8")).length;
    scenarioCount++;
}
assert.ok(scenarioCount > 0 && stepCount > 0);
const steps = readSteps(scenarioText);
assert.deepEqual(readSteps("[]"), []);
assert.throws(() => readSteps("{}"), /Browser scenario must be an array/);
assert.throws(() => readSteps('[{"name":"V12b"}]'), /V12b.*JavaScript expression/);
assert.throws(() => readSteps('[{"name":"upload","js":"1","files":{"selectorJs":"a","paths":[]}}]'), /upload.*file picker/);
assert.throws(() => readSteps('[{"name":"save","js":"1","save":{"js":"1"}}]'), /save.*download/);
const archiveStep = steps.find(step => step.name.startsWith("V12b"));
const archive = archiveStep.save;
for (const step of steps) assert.equal(typeof step.js, "string", step.name);
const load = steps.find(step => step.name.startsWith("V17"));
const restored = steps.find(step => step.name.startsWith("V18"));
const evaluate = code => Function(`return (${code})`)();
assert.deepEqual(load.files.paths, [archive.path]);
assert.equal(archive.path, "@run/viewer.semio-archive");
const pathResolver = runner.slice(runner.indexOf("let runFilesDir"), runner.indexOf("const stepResults:"));
const makeResolver = Function("out", "mkdtempSync", "join", "fixtureDirectory", "fixtureReceipt", "readFileSync", "createHash", `${stripTypeScriptTypes(pathResolver)}\nreturn resolveScenarioPath;`);
let runNumber = 0;
const createRunDir = prefix => prefix + ++runNumber;
const firstRun = makeResolver(dir, createRunDir, join);
const secondRun = makeResolver(dir, createRunDir, join);
assert.equal(firstRun(archive.path), firstRun(load.files.paths[0]));
assert.notEqual(firstRun(archive.path), secondRun(archive.path));
for (const [file, names] of [
    ["process-actions-transfer.json", ["x-transfer-document.semio-archive", "x-transfer-box.step"]],
    ["process-actions-historyedit.json", ["he-document.semio-archive"]],
]) {
    const transfer = readSteps(readFileSync(join(dir, file), "utf8"));
    for (const name of names) {
        const path = `@run/${name}`;
        const saveIndex = transfer.findIndex(step => step.save?.path === path);
        const loadIndex = transfer.findIndex(step => step.files?.paths.includes(path));
        assert.ok(saveIndex >= 0 && loadIndex > saveIndex, `${file} must create its own ${name}`);
        assert.equal(firstRun(transfer[saveIndex].save.path), firstRun(transfer[loadIndex].files.paths[0]));
        assert.notEqual(firstRun(path), secondRun(path));
    }
}
assert.equal(firstRun("fixture.stl"), "fixture.stl");
assert.equal(firstRun("🗑️generated/fixture.stl"), join(dir, "fixture.stl"));
assert.equal(firstRun("🗑️generated/fixture.stl"), secondRun("🗑️generated/fixture.stl"));
assert.throws(() => firstRun("🗑️generated/../outside"), /Invalid browser fixture filename/);
const stagedBytes = Buffer.from("expected fixture bytes");
const stage = join(dir, "staged-fixtures");
const fixtureReceipt = { fixtures: { "fixture.stl": createHash("sha256").update(stagedBytes).digest("hex") } };
let fixtureBytes = stagedBytes;
const stagedRun = makeResolver(dir, createRunDir, join, stage, fixtureReceipt, path => {
    assert.equal(path, join(stage, "fixture.stl"));
    return fixtureBytes;
}, createHash);
assert.equal(stagedRun("🗑️generated/fixture.stl"), join(stage, "fixture.stl"));
fixtureBytes = Buffer.from("changed fixture bytes");
assert.throws(() => stagedRun("🗑️generated/fixture.stl"), /Fixture fixture.stl changed after preflight/);
assert.throws(() => firstRun("@run/../outside"), /Invalid run fixture filename/);
const uploadCode = runner.slice(runner.indexOf("function scenarioRelativePath"), runner.indexOf("async function performActions"));
const makeUploadCheck = Function("out", "relative", "sep", "existsSync", "savedFiles", "createHash", "readFileSync", `${stripTypeScriptTypes(uploadCode)}\nreturn uploadFileError;`);
const savedFixture = join(dir, "files-own", "fixture.stl");
const receiptRows = { "@run/fixture.stl": { path: "files-own/fixture.stl", sha256: createHash("sha256").update(stagedBytes).digest("hex") } };
let uploadBytes = stagedBytes;
const upload = makeUploadCheck(dir, relative, sep, path => path === savedFixture || path === "supplied.stl", receiptRows, createHash, () => uploadBytes);
assert.equal(upload("@run/fixture.stl", savedFixture), "");
assert.equal(upload("supplied.stl", "supplied.stl"), "");
assert.match(upload("@run/other.stl", savedFixture), /missing same-run save receipt/);
assert.match(upload("@run/fixture.stl", "supplied.stl"), /missing same-run save receipt/);
assert.match(upload("@run/fixture.stl", "absent"), /missing upload file/);
uploadBytes = Buffer.from("modified after saving");
assert.match(upload("@run/fixture.stl", savedFixture), /saved upload .* changed/);
const pickerWaitBudget = [...load.js.matchAll(/,(\d+),/g)].reduce((total, match) => total + Number(match[1]), 0);
assert.ok(pickerWaitBudget > 0 && load.timeoutMs >= pickerWaitBudget + 30_000);

const bytes = Uint8Array.from({ length: 20_313 }, (_, i) => i % 256);
const host = { dataset: { instancesJson: JSON.stringify([{label: "Stock"}]) } };
globalThis.document = {
    querySelector: selector => selector === ".semio-world-3d-host" ? host : null,
    querySelectorAll: () => [{}],
};
globalThis.window = {
    __dl: [{name:"test.semio-archive", bytes, size:bytes.length}],
    __fileReq: [],
    __h: {
        actions: async () => {},
        click: async name => {
            assert.equal(name, "Import Document…");
            window.__fileReq.push({accept: ".semio-archive"});
        },
        until: async predicate => assert.ok(predicate()),
        ok: assert.ok,
        json: JSON.stringify,
        notices: () => [],
    },
};
assert.equal(await evaluate(archiveStep.js), String(bytes.length));
assert.deepEqual(Buffer.from(await evaluate(archive.js), "base64"), Buffer.from(bytes));
await evaluate(load.js);
await assert.rejects(() => evaluate(restored.js));
host.dataset.instancesJson = JSON.stringify([{label: "Timber Beam"}]);
await evaluate(restored.js);
console.log(`Pass: ${stepCount} steps across ${scenarioCount} scenarios, scenario identity, archive bytes, viewer picker, and restored scene.`);
