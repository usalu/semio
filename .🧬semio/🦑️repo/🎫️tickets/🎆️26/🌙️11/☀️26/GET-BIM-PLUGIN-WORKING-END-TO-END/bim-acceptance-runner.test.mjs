import assert from "node:assert/strict";
import { test } from "node:test";
import { acceptanceEvidenceV1, argumentsV1, provenanceInputsV1, runScenariosV1, scenarioEnvironmentV1, scenariosV1, validateManifestV1 } from "./bim-acceptance-runner.mjs";

const args = ["--source-root", "/capture", "--provenance", "/run/provenance.json", "--component-sha256", "a".repeat(64), "--source", "changed/file.rs"];
const command = { id: "setActiveExample", kind: "view", args: [{ id: "exampleId", required: true, schema: { kind: "string" } }], semantics: { execution: { interactiveJob: "migrated" } } };
const manifest = { manifest: { apps: [{ id: "s.bim.model@1/*#viewer", commands: [command] }] } };
const provenance = { schema: "semio.cargo.provenance-receipt/v1", cwd: "/capture", status: 0, strings: [], inputs: [["/capture/changed/file.rs", "file", "abc"]], units: [{ message: { filenames: ["/output/wasm32-wasip2/component.wasm"] }, inputs: [0] }] };

test("requires an exact run and source paths", () => {
  assert.deepEqual(argumentsV1(args).sources, ["changed/file.rs"]);
  for (const invalid of [[], args.slice(0, -2), [...args, "--source-root", "/other"], [...args.slice(0, -1), "../escape"], [...args.slice(0, 5), "bad", ...args.slice(6)]]) assert.throws(() => argumentsV1(invalid));
});

test("requires the classified Viewer command", () => {
  validateManifestV1(manifest);
  for (const changed of [{ ...command, kind: "mutation" }, { ...command, semantics: {} }, { ...command, args: [] }]) assert.throws(() => validateManifestV1({ manifest: { apps: [{ id: "s.bim.model@1/*#viewer", commands: [changed] }] } }));
  assert.throws(() => validateManifestV1({ manifest: { apps: [] } }));
});

test("requires the named WASM compiler input from the exact successful run", () => {
  assert.deepEqual([...provenanceInputsV1(provenance, "/capture", ["changed/file.rs"]).get("changed/file.rs")], ["abc"]);
  assert.throws(() => provenanceInputsV1(provenance, "/other", ["changed/file.rs"]));
  assert.throws(() => provenanceInputsV1({ ...provenance, status: 1 }, "/capture", ["changed/file.rs"]));
  assert.throws(() => provenanceInputsV1({ ...provenance, units: [] }, "/capture", ["changed/file.rs"]));
  const windows = { ...provenance, cwd: "C:\\capture", inputs: [["C:\\capture\\changed\\file.rs", "file", "abc"]], units: [{ message: { filenames: ["C:\\out\\wasm32-wasip2\\component.wasm"] }, inputs: [0] }] };
  assert.deepEqual([...provenanceInputsV1(windows, "C:\\capture", ["changed/file.rs"]).get("changed/file.rs")], ["abc"]);
});

test("orders Viewer first and parses each fresh full-run download", () => {
  assert.deepEqual(scenariosV1.map(({ name, oracle }) => [name, oracle]), [["house-viewer", undefined], ["house", "house"], ["office", "office"], ["demo-edited", "demoEdited"]]);
  assert.ok(scenariosV1[0].viewer && scenariosV1[3].edit);
  assert.equal(new Set(scenariosV1.slice(1).map(s => s.file)).size, 3);
});

test("sets exact Viewer and edited Demo flags and capacity", () => {
  const viewer = scenarioEnvironmentV1({}, "a".repeat(64), scenariosV1[0]);
  const demo = scenarioEnvironmentV1({}, "a".repeat(64), scenariosV1[3]);
  assert.equal(viewer.BIM_SMOKE_VIEWER_ONLY, "1");
  assert.equal(viewer.BIM_SMOKE_EDIT_DEMO, "0");
  for (const key of ["BIM_SMOKE_EDIT_DEMO", "BIM_SMOKE_ARCHIVE", "BIM_SMOKE_VERIFY_CAMERA", "BIM_SMOKE_TRACE"]) assert.equal(demo[key], "1");
  assert.equal(demo.BIM_SMOKE_VIEWER_ONLY, "0");
  assert.equal(scenariosV1[3].memory, 2048);
  assert.equal(scenariosV1[1].memory ?? 3072, 3072);
  assert.equal(scenariosV1[2].memory ?? 3072, 3072);
});

test("stops the sequence immediately on a failure", async () => {
  const visited = [];
  await assert.rejects(runScenariosV1(async scenario => {
    visited.push(scenario.name);
    if (scenario.name === "house") throw new Error("browser or oracle failed");
  }), /browser or oracle failed/u);
  assert.deepEqual(visited, ["house-viewer", "house"]);
});

test("selects only requested scenarios in requested order and reports them", async () => {
  const selected = argumentsV1([...args, "--scenario", "office", "--scenario", "demo-edited"]).scenarios;
  assert.deepEqual(selected.map(row => row.name), ["office", "demo-edited"]);
  assert.deepEqual(argumentsV1(args).scenarios.map(row => row.name), scenariosV1.map(row => row.name));
  assert.deepEqual(argumentsV1([...args, "--scenario", "demo-edited", "--scenario", "office"]).scenarios.map(row => row.name), ["demo-edited", "office"]);
  for (const extra of [["--scenario", "missing"], ["--scenario", "office", "--scenario", "office"], ["--scenario"]]) assert.throws(() => argumentsV1([...args, ...extra]));
  const visited = []; await runScenariosV1(async scenario => visited.push(scenario.name), selected);
  assert.deepEqual(visited, ["office", "demo-edited"]);
  assert.equal(acceptanceEvidenceV1("/evidence", selected), "Acceptance passed; scenarios: office, demo-edited; evidence: /evidence");
});
