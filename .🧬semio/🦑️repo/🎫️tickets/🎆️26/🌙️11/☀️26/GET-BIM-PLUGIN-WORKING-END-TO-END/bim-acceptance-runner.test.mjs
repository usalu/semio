import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { Server } from "node:http";
import { readFileSync } from "node:fs";
import { mkdir, mkdtemp, readFile, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { Database } from "bun:sqlite";
import compilerBindingCases from "./bim-acceptance-compiler-binding.vectors.json" with { type: "json" };
import originCases from "./bim-acceptance-origin.vectors.json" with { type: "json" };
import pagesBrowserCases from "./bim-pages-browser-proof-vectors.json" with { type: "json" };
import executionCases from "./bim-acceptance-runtime.json" with { type: "json" };
import provenanceCases from "./bim-acceptance-provenance.json" with { type: "json" };
import { acceptanceRuntimeV1, acceptanceEvidenceV1, openAcceptanceSiteV1, acceptanceBrowserEnvironmentV1, argumentsV1, guardedCompilerRootV1, houseExportPhasesV1, ifcOracleArgsV1, main, pagesBrowserProofV1, provenanceInputsV1, publicationModuleV1, run, runScenariosV1, scenarioEnvironmentV1, scenarioOutputV1, scenariosV1, validateManifestV1, verifyBimCompilerArtifactV1, verifyBimReleaseInvocationV1, verifyBimReleaseReceiptV1, verifyPagesBrowserProofV1, withAcceptanceSourceCutV1 } from "./bim-acceptance-runner.mjs";

const args = ["--source-root", "/capture", "--provenance", "/run/provenance.json", "--component-sha256", "a".repeat(64), "--source", "changed/file.rs"];
const command = { id: "setActiveExample", kind: "view", args: [{ id: "exampleId", required: true, schema: { kind: "string" } }], semantics: { execution: { interactiveJob: "migrated" } } };
const manifest = { manifest: { apps: [{ id: "s.bim.model@1/*#viewer", commands: [command] }] } };
const provenance = { schema: "semio.cargo.provenance-receipt/v1", cwd: "/capture", status: 0, strings: [], inputs: [["/capture/changed/file.rs", "file", "abc"]], units: [{ message: { filenames: ["/output/wasm32-wasip2/component.wasm"] }, inputs: [0] }] };

test("acceptance tools stay inside one host grant when the runtime is pinned", () => {
  using db = new Database(":memory:");
  const expected = db.query("select (?1 and ?2 in ('bun', 'python')) as direct");
  for (const row of executionCases) {
    const runtime = row.absolute ? resolve("pinned-tools", row.tool) : row.tool;
    const env = { SEMIO_MACHINE_STATE_DIRECTORY: resolve("bim-state"), BIM_PUBLICATION_MODULE: resolve("published"), ["SEMIO_TOOL_" + row.tool.toUpperCase()]: runtime };
    const plan = acceptanceRuntimeV1(row.args, env);
    assert.equal(Boolean(row.budget), Boolean(expected.get(Number(row.absolute), row.tool).direct), row.id);
    if (!row.budget) {
      assert.deepEqual(plan, { args: row.args, env }, row.id);
      continue;
    }
    assert.ok(plan.args.includes(row.budget), row.id);
    assert.equal(plan.args[plan.args.indexOf("--") + 1], runtime, row.id);
    assert.deepEqual(plan.args.slice(plan.args.indexOf("--") + 2), row.payload, row.id);
    assert.equal(plan.env.SEMIO_MACHINE_STATE_DIRECTORY, undefined, row.id);
    assert.equal(plan.env.BIM_PUBLICATION_MODULE, env.BIM_PUBLICATION_MODULE, row.id);
  }
});

test("installed IFC reader is explicit and requires the pinned version", () => {
  assert.equal(argumentsV1(args)["--ifc-reader"], undefined);
  assert.equal(argumentsV1([...args, "--ifc-reader", "installed"])["--ifc-reader"], "installed");
  assert.throws(() => argumentsV1([...args, "--ifc-reader", "other"]));
  assert.throws(() => argumentsV1([...args, "--ifc-reader", "installed", "--ifc-reader", "installed"]));
  const normal = ifcOracleArgsV1(undefined, "/oracle", "/model", "house");
  assert.deepEqual(normal.slice(0, 7), ["tools", "exec", "uv", "--", "run", "--offline", "--no-project"]);
  assert.ok(normal.includes("ifcopenshell==0.8.4.post1"));
  const installed = ifcOracleArgsV1("installed", "/oracle", "/model", "house");
  assert.deepEqual(installed.slice(0, 6), ["tools", "exec", "--light", "python", "--", "-c"]);
  assert.match(installed[6], /version == actual == '0\.8\.4\.post1'/u);
  assert.deepEqual(installed.slice(-3), ["/oracle", "/model", "house"]);
});

test("source cut requires one full lowercase digest", () => {
  assert.equal(argumentsV1([...args, "--source-cut", "b".repeat(64)])["--source-cut"], "b".repeat(64));
  for (const extra of [["--source-cut", "b".repeat(63)], ["--source-cut", "B".repeat(64)], ["--source-cut", "b".repeat(64), "--source-cut", "b".repeat(64)]]) assert.throws(() => argumentsV1([...args, ...extra]));
});

test("holds the exact managed source throughout acceptance and releases on failure", async () => {
  const digest = "b".repeat(64), signal = new AbortController().signal;
  const snapshot = { origin: "/workspace", root: "/capture", digest };
  let held = false, calls = 0;
  const hold = async (workspace, root, receivedSignal, body) => {
    assert.equal(workspace, "/workspace"); assert.equal(root, "/capture"); assert.equal(receivedSignal, signal);
    held = true;
    try { return await body(snapshot); } finally { held = false; }
  };
  await assert.rejects(withAcceptanceSourceCutV1("/workspace", "/capture", digest, signal, hold, async () => { assert.equal(held, true); calls++; throw new Error("failed check"); }), /failed check/u);
  assert.equal(held, false); assert.equal(calls, 1);
  for (const [key, value] of [["origin", "/other"], ["root", "/other"], ["digest", "c".repeat(64)]]) {
    const bad = async (workspace, root, receivedSignal, body) => body({ ...snapshot, [key]: value });
    await assert.rejects(withAcceptanceSourceCutV1("/workspace", "/capture", digest, signal, bad, async () => calls++));
  }
  assert.equal(calls, 1);
});

test("requires an exact run and source paths", () => {
  assert.deepEqual(argumentsV1(args).sources, ["changed/file.rs"]);
  for (const invalid of [[], args.slice(0, -2), [...args, "--source-root", "/other"], [...args.slice(0, -1), "../escape"], [...args.slice(0, 5), "bad", ...args.slice(6)]]) assert.throws(() => argumentsV1(invalid));
});

test("selects the exact playground origin for publication and browser checks", () => {
  assert.equal(argumentsV1(args).home, "http://127.0.0.1:6307");
  assert.equal(argumentsV1([...args, "--url", "http://127.0.0.1:6308/"]).home, "http://127.0.0.1:6308");
  for (const url of ["http://localhost:6308/example", "http://localhost:6308/?example=house", "http://u:p@localhost:6308", "file:///tmp"]) assert.throws(() => argumentsV1([...args, "--url", url]));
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

test("recognizes only issued mirror aliases for pinned WASM compiler inputs", async () => {
  using db = new Database(":memory:");
  const expected = db.query("SELECT ? = 'original' AND ? = 'authored' AS accepted");
  const generated = resolve(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  for (const { name, marker, target, accept } of provenanceCases) {
    assert.equal(Boolean(expected.get(marker, target).accepted), accept, name);
    const root = await realpath(await mkdtemp(resolve(generated, "p-")));
    try {
      const authored = resolve(root, "changed"), foreign = resolve(root, "foreign");
      const mirror = resolve(root, ".cache/w/b436db0eff"), observed = resolve(mirror, "changed/file.rs");
      for (const path of [authored, foreign, mirror]) await mkdir(path, { recursive: true });
      for (const path of [authored, foreign]) await writeFile(resolve(path, "file.rs"), "contents");
      await symlink(target === "authored" ? authored : foreign, resolve(mirror, "changed"), "junction");
      if (marker !== "absent") await writeFile(resolve(mirror, ".semio-mirror.json"), JSON.stringify({
        schema: "semio.cargo.closed-workspace-mirror/v1", root: marker === "original" ? root : foreign,
      }));
      const receipt = { ...provenance, cwd: root, inputs: [[observed, "file", "abc"]] };
      const read = () => provenanceInputsV1(receipt, root, ["changed/file.rs"]);
      if (accept) assert.deepEqual([...read().get("changed/file.rs")], ["abc"], name);
      else assert.throws(read, /No unique WASM compiler input/, name);
    } finally {
      await rm(root, { recursive: true });
    }
  }
});

test("orders Viewer first and parses each fresh full-run download", () => {
  assert.deepEqual(scenariosV1.map(({ name, oracle }) => [name, oracle]), [["house-viewer", undefined], ["house", "house"], ["office", "office"], ["demo-edited", "demoEdited"], ["model-from-scratch", undefined], ["small-house", undefined], ["documents", undefined], ["narrow-accessibility", undefined], ["gaps-editing", undefined], ["gaps-views", undefined], ["gaps-groups", undefined], ["gaps-annotations", undefined], ["gaps-files", undefined], ["gaps-offline", undefined], ["gaps-large-ifc", undefined]]);
  assert.ok(scenariosV1[0].viewer && scenariosV1[3].edit);
  const files = scenariosV1.slice(1).flatMap(s => s.file ?? []);
  assert.equal(new Set(files).size, files.length);
  assert.equal(files.length, 6);
  for (const scenario of scenariosV1.filter(s => s.group)) assert.equal(scenarioEnvironmentV1({}, "a".repeat(64), scenario).BIM_SMOKE_GROUP, scenario.name);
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
  assert.deepEqual(argumentsV1(args).scenarios.map(row => row.name), scenariosV1.filter(row => !row.optIn).map(row => row.name));
  assert.deepEqual(argumentsV1([...args, "--scenario", "demo-edited", "--scenario", "office"]).scenarios.map(row => row.name), ["demo-edited", "office"]);
  for (const extra of [["--scenario", "missing"], ["--scenario", "office", "--scenario", "office"], ["--scenario"]]) assert.throws(() => argumentsV1([...args, ...extra]));
  const visited = []; await runScenariosV1(async scenario => visited.push(scenario.name), selected);
  assert.deepEqual(visited, ["office", "demo-edited"]);
  assert.equal(acceptanceEvidenceV1("/evidence", selected), "Acceptance passed; scenarios: office, demo-edited; evidence: /evidence");
});

test("world format checks are opt-in and require the House scenario", () => {
  assert.equal(argumentsV1(args).worldFormats, false);
  const options = argumentsV1([...args, "--scenario", "house", "--formats", "world"]);
  assert.equal(options.worldFormats, true);
  assert.equal(scenarioEnvironmentV1({}, "a".repeat(64), options.scenarios[0], options.worldFormats).BIM_SMOKE_WORLD_FORMATS, "1");
  assert.equal(scenarioEnvironmentV1({}, "a".repeat(64), scenariosV1[2], options.worldFormats).BIM_SMOKE_WORLD_FORMATS, "0");
  assert.throws(() => argumentsV1([...args, "--scenario", "office", "--formats", "world"]));
  assert.throws(() => argumentsV1([...args, "--formats", "other"]));
  const all = argumentsV1([...args, "--scenario", "house", "--formats", "all"]);
  assert.equal(all.worldFormats, true);
  assert.equal(all.houseSheetsBcf, true);
  assert.equal(scenarioEnvironmentV1({}, "a".repeat(64), all.scenarios[0], all.worldFormats, all.houseSheetsBcf).BIM_SMOKE_HOUSE_SHEETS_BCF, "1");
  assert.equal(scenarioEnvironmentV1({}, "a".repeat(64), scenariosV1[0], all.worldFormats, all.houseSheetsBcf).BIM_SMOKE_HOUSE_SHEETS_BCF, "0");
  assert.throws(() => argumentsV1([...args, "--scenario", "office", "--formats", "all"]));
  assert.throws(() => argumentsV1([...args, "--formats", "all", "--formats", "world"]));
});

test("isolates all House outputs in ordered independent browser phases", async () => {
  const options = argumentsV1([...args, "--scenario", "house", "--house-isolated", "all"]);
  assert.deepEqual(options.scenarios, houseExportPhasesV1);
  assert.deepEqual(options.scenarios.map(s => s.format), ["ifc", "glb", "gbxml", "svg", "bcf", "pdf"]);
  assert.equal(new Set(options.scenarios.map(s => s.file)).size, 6);
  for (const phase of options.scenarios) {
    const env = scenarioEnvironmentV1({}, "a".repeat(64), phase);
    assert.equal(env.BIM_SMOKE_HOUSE_FORMAT, phase.format);
    assert.equal(env.BIM_SMOKE_COMPONENT_SHA256, "a".repeat(64));
    assert.equal(phase.memory ?? 3072, 3072);
  }
  for (const extra of [["--scenario", "office", "--house-isolated", "all"], ["--scenario", "house", "--house-isolated", "all", "--formats", "all"], ["--scenario", "house", "--house-isolated", "unknown"]]) assert.throws(() => argumentsV1([...args, ...extra]));
  const visited = [];
  await assert.rejects(runScenariosV1(async phase => { visited.push(phase.format); if (phase.format === "gbxml") throw Error("phase failed"); }, options.scenarios), /phase failed/);
  assert.deepEqual(visited, ["ifc", "glb", "gbxml"]);
});

const isolatedSelections = JSON.parse(readFileSync(new URL("./bim-isolated-format-selection.json", import.meta.url), "utf8"));

test("runs selected isolated House formats once in requested order", () => {
  const database = new Database(":memory:");
  try {
    const oracle = database.query(`
      WITH requested AS (
        SELECT key, value FROM json_each(CASE WHEN ?1 = 'all' THEN ?2 ELSE json_array() END)
        UNION ALL
        SELECT key, value FROM json_each(?3) WHERE ?1 != 'all'
      )
      SELECT CASE WHEN count(*) = count(DISTINCT value) AND count(*) =
        sum(value IN (SELECT value FROM json_each(?2)))
      THEN json_group_array(value ORDER BY key) END AS selected FROM requested`);
    const known = JSON.stringify(isolatedSelections.formats);
    for (const { selection, expected } of isolatedSelections.cases) {
      const { selected } = oracle.get(selection, known, JSON.stringify(selection.split(",")));
      assert.deepEqual(selected === null ? null : JSON.parse(selected), expected, selection);
      const input = [...args, "--scenario", "office", "--scenario", "house", "--house-isolated", selection];
      if (expected === null) assert.throws(() => argumentsV1(input), undefined, selection);
      else assert.deepEqual(argumentsV1(input).scenarios.map(scenario => scenario.name), ["office", ...expected.map(format => `house-${format}`)]);
    }
  } finally {
    database.close();
  }
});

test("uses normal runtime diagnostics in the House gbXML routes", () => {
  const database = new Database(":memory:");
  try {
    const oracle = database.query("SELECT CASE WHEN ?1 = 'gbxml' OR (?2 AND ?3 = 'house') THEN '0' END AS preference");
    const scenarios = new Map([...scenariosV1, ...houseExportPhasesV1].map(scenario => [scenario.name, scenario]));
    for (const { scenario, worldFormats, preference } of isolatedSelections.diagnostics) {
      const spec = scenarios.get(scenario);
      assert.equal(oracle.get(spec.format ?? null, worldFormats, spec.name).preference, preference);
      const env = scenarioEnvironmentV1({}, "a".repeat(64), spec, worldFormats);
      assert.equal(env.BIM_SMOKE_GUEST_DIAGNOSTICS ?? null, preference);
      assert.equal(env.BIM_SMOKE_TRACE, "1");
    }
  } finally {
    database.close();
  }
});

test("gbXML observe diagnostics are isolated to the selected phase", () => {
  const option = ["--scenario", "house", "--house-isolated", "gbxml,svg", "--gbxml-diagnostics", "observe"];
  const options = argumentsV1([...args, ...option]);
  assert.equal(options["--gbxml-diagnostics"], "observe");
  const flags = ["BIM_SMOKE_GUEST_DIAGNOSTICS", "BIM_SMOKE_GUEST_CONSOLE", "BIM_SMOKE_GBXML_GUARD", "BIM_SMOKE_GBXML_PROCESS"];
  const inherited = Object.fromEntries(flags.map(key => [key, "unsafe"]));
  const observe = scenarioEnvironmentV1(inherited, "a".repeat(64), options.scenarios[0], false, false, options["--gbxml-diagnostics"]);
  assert.deepEqual(flags.map(key => observe[key]), ["1", "observe", "1", "1"]);
  const other = scenarioEnvironmentV1(inherited, "a".repeat(64), options.scenarios[1], false, false, options["--gbxml-diagnostics"]);
  assert.deepEqual(flags.map(key => other[key]), [undefined, undefined, undefined, undefined]);
  const normal = scenarioEnvironmentV1(inherited, "a".repeat(64), options.scenarios[0]);
  assert.deepEqual(flags.map(key => normal[key]), ["0", undefined, "1", undefined]);
  for (const extra of [
    ["--gbxml-diagnostics", "observe"],
    ["--scenario", "house", "--house-isolated", "svg", "--gbxml-diagnostics", "observe"],
    ["--scenario", "house", "--formats", "world", "--gbxml-diagnostics", "observe"],
    ["--scenario", "house", "--house-isolated", "gbxml", "--gbxml-diagnostics", "suppress"],
    [...option, "--gbxml-diagnostics", "observe"],
  ]) assert.throws(() => argumentsV1([...args, ...extra]));
  assert.equal(argumentsV1([...args, "--scenario", "house", "--house-isolated", "all", "--gbxml-diagnostics", "observe"]).scenarios.filter(row => row.format === "gbxml").length, 1);
});

test("observed gbXML flag fixture agrees with SQLite", () => {
  const database = new Database(":memory:");
  try {
    const oracle = database.query(`SELECT CASE WHEN ?1 = 'house-gbxml' AND NOT ?2 AND ?3 = 'observe' THEN json_array('1','observe','1','1') WHEN ?1 = 'house-gbxml' OR (?1 = 'house' AND ?2) THEN json_array('0',NULL,'1',NULL) ELSE json_array(NULL,NULL,NULL,NULL) END AS flags`);
    const scenarios = new Map([...scenariosV1, ...houseExportPhasesV1].map(scenario => [scenario.name, scenario]));
    const keys = ["BIM_SMOKE_GUEST_DIAGNOSTICS", "BIM_SMOKE_GUEST_CONSOLE", "BIM_SMOKE_GBXML_GUARD", "BIM_SMOKE_GBXML_PROCESS"];
    for (const { scenario, worldFormats, mode, expected } of isolatedSelections.observedDiagnostics) {
      assert.deepEqual(JSON.parse(oracle.get(scenario, worldFormats, mode).flags), expected);
      const env = scenarioEnvironmentV1({}, "a".repeat(64), scenarios.get(scenario), worldFormats, false, mode);
      assert.deepEqual(keys.map(key => env[key] ?? null), expected);
    }
  } finally { database.close(); }
});

test("publication scopes match the fixture and independent SQLite resolver", async () => {
  const { workspace, cases } = JSON.parse(readFileSync(new URL("./bim-publication-scope-fixture.json", import.meta.url), "utf8"));
  const database = new Database(":memory:", { strict: true });
  try {
    const oracle = database.query(`SELECT CASE WHEN ?2 IS NULL THEN ?1 || '/.cache/b/p/m/browser/prototype/modules/🏬️bim' WHEN ?2 = 'source-cut' AND length(?3)=64 AND ?3 NOT GLOB '*[^a-f0-9]*' THEN ?1 || '/.cache/b/p/m/c/' || ?3 || '/browser/prototype/modules/🏬️bim' END AS path`);
    for (const { scope, cut, expected } of cases) {
      assert.equal(oracle.get(workspace, scope, cut).path, expected);
      const extra = [...(scope ? ["--publication", scope] : []), ...(cut ? ["--source-cut", cut] : [])];
      if (expected === null) assert.throws(() => argumentsV1([...args, ...extra]));
      else assert.equal(await publicationModuleV1(resolve(sep, workspace.slice(1)), argumentsV1([...args, ...extra])), resolve(sep, expected.slice(1)));
    }
  } finally {
    database.close();
  }
});

test("pins explicit source bytes and refuses unsafe paths", () => {
  const sha = "a".repeat(64);
  const option = ["--source-sha256", sha + "=local/source.rs"];
  const options = argumentsV1([...args, ...option]);
  assert.equal(options.sourcePins.get("local/source.rs"), sha);
  assert.deepEqual(options.sources, ["changed/file.rs", "local/source.rs"]);
  assert.throws(() => argumentsV1([...args, ...option, ...option]));
  for (const path of ["../out", "/out", "C:/out", "empty//out"]) {
    assert.throws(() => argumentsV1([...args, "--source-sha256", sha + "=" + path]));
  }
});

test("binds the served Wasm to a unique matching compiler artifact", () => {
  const name = "semio_hub_bim_component";
  const path = "/output/wasm32-wasip2/prototype/" + name + ".wasm";
  const sha = "a".repeat(64);
  const unit = { message: { reason: "compiler-artifact", target: { name }, filenames: [path] }, artifacts: [{ path: 0, sha256: sha, stagedSha256: sha }] };
  const receipt = { strings: [path], units: [unit] };
  verifyBimCompilerArtifactV1(receipt, sha);
  assert.throws(() => verifyBimCompilerArtifactV1(receipt, "b".repeat(64)));
  assert.throws(() => verifyBimCompilerArtifactV1({ ...receipt, units: [unit, unit] }, sha));
  const wrongStaged = { ...unit, artifacts: [{ ...unit.artifacts[0], stagedSha256: "b".repeat(64) }] };
  assert.throws(() => verifyBimCompilerArtifactV1({ ...receipt, units: [wrongStaged] }, sha));
});

test("House phases own separate outputs even for the same download name", async () => {
  const parent = new URL("./🗑️generated/", import.meta.url);
  await mkdir(parent, { recursive: true });
  const runs = await mkdtemp(new URL("acceptance-output-", parent));
  try {
    const phases = houseExportPhasesV1.slice(0, 2);
    const outputs = await Promise.all(phases.map(phase => scenarioOutputV1(runs, phase)));
    const file = (output) => resolve(output, "same-name");
    await Promise.all(outputs.map((output, index) => writeFile(file(output), phases[index].name, { flags: "wx" })));
    assert.deepEqual(await Promise.all(outputs.map(output => readFile(file(output), "utf8"))), phases.map(phase => phase.name));
    await assert.rejects(scenarioOutputV1(runs, phases[0]), { code: "EEXIST" });
  } finally {
    await rm(runs, { recursive: true, force: true });
  }
});

test("keeps testing independent phases when requested and reports every failure", async () => {
  assert.equal(argumentsV1([...args, "--keep-going"]).keepGoing, true);
  assert.throws(() => argumentsV1([...args, "--keep-going", "--keep-going"]));
  const rows = isolatedSelections.failurePolicy;
  const phases = rows.map(row => houseExportPhasesV1.find(phase => phase.name === row.scenario));
  const outcomes = new Map(rows.map(row => [row.scenario, row.status]));
  const visited = [];
  const failures = await runScenariosV1(async phase => {
    visited.push(phase.name);
    if (outcomes.get(phase.name) === "failed") throw new Error(phase.name);
  }, phases, { keepGoing: true });
  const database = new Database(":memory:", { strict: true });
  try {
    const expected = database.query("SELECT json_extract(value, '$.scenario') AS scenario, json_extract(value, '$.status') AS status FROM json_each(?) ORDER BY key").all(JSON.stringify(rows));
    assert.deepEqual(visited, expected.map(row => row.scenario));
    assert.deepEqual(failures.map(({ scenario, error }) => [scenario, error.message]), expected.filter(row => row.status === "failed").map(row => [row.scenario, row.scenario]));
  } finally { database.close(); }
});

test("publication changes and cancellation stop a continuing sweep", async () => {
  const cancelled = new AbortController();
  const settings = { keepGoing: true, signal: cancelled.signal };
  let actions = 0;
  await assert.rejects(runScenariosV1(async () => { actions++; }, scenariosV1, {
    ...settings,
    afterScenario: async () => { throw new Error("Publication changed"); },
  }), /Publication changed/u);
  assert.equal(actions, 1);
  actions = 0;
  await assert.rejects(runScenariosV1(async () => {
    actions++;
    cancelled.abort(new Error("Cancelled"));
    throw new Error("The scenario was interrupted");
  }, scenariosV1, settings), /Cancelled/u);
  assert.equal(actions, 1);
});

test("release Pages mode selects the release module without changing source-cut authority", async () => {
  const options = argumentsV1([...args, "--publication", "release"]);
  assert.match((await publicationModuleV1(process.cwd(), options)).replaceAll("\\", "/"), /browser\/release\/modules\/🏬️bim$/u);
  assert.throws(() => argumentsV1([...args, "--publication", "unknown"]));
});

test("static candidate serving requires an absolute release site", () => {
  const parsed = argumentsV1([...args, "--publication", "release", "--site", "/candidate"]);
  assert.equal(parsed["--site"], "/candidate");
  assert.throws(() => argumentsV1([...args, "--site", "candidate"]));
  assert.throws(() => argumentsV1([...args, "--site", "/candidate"]));
  assert.throws(() => argumentsV1([...args, "--publication", "release", "--site", "/candidate", "--url", "http://localhost:3000"]));
});

test("offline edit is opt-in and requires a pinned release candidate", () => {
  assert.ok(!argumentsV1(args).scenarios.some(row => row.name === "gaps-offline"));
  assert.throws(() => argumentsV1([...args, "--scenario", "gaps-offline"]));
  assert.throws(() => argumentsV1([...args, "--scenario", "gaps-offline", "--publication", "release", "--site", "/candidate"]));
  const parsed = argumentsV1([...args, "--scenario", "gaps-offline", "--publication", "release", "--site", "/candidate", "--candidate-pin", "b".repeat(64)]);
  assert.deepEqual(parsed.scenarios.map(row => row.name), ["gaps-offline"]);
});

const lifecycleDirectory = new URL("./🗑️generated/", import.meta.url);
await mkdir(lifecycleDirectory, { recursive: true });

test("a successful scenario child leaves readable evidence", async () => {
  const folder = await mkdtemp(new URL("child-", lifecycleDirectory));
  try {
    const log = resolve(folder, "child.log");
    const env = { ...process.env, SEMIO_LANGUAGE: "en" };
    delete env.SEMIO_TOOL_BUN;
    await run("repo", ["tools", "exec", "--light", "bun", "--", "-e", "console.log('scenario-child')"], env, log);
    assert.match(await readFile(log, "utf8"), /scenario-child/u);
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
});

test("static acceptance closes its listener on an invalid provenance path", async () => {
  const folder = await mkdtemp(new URL("site-", lifecycleDirectory));
  const listen = Server.prototype.listen;
  let server;
  try {
    Server.prototype.listen = function (...args) {
      server = this;
      return Reflect.apply(listen, this, args);
    };
    await assert.rejects(main([
      "--publication", "release", "--site", folder, "--source-root", folder,
      "--provenance", resolve(folder, "missing.json"), "--source", "changed.rs",
      "--component-sha256", "a".repeat(64),
    ]), { code: "ENOENT" });
    assert.ok(server, "The static site must have opened a listener");
    assert.equal(server.listening, false);
  } finally {
    Server.prototype.listen = listen;
    if (server?.listening) await new Promise((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
    await rm(folder, { recursive: true, force: true });
  }
});

test("validates immutable site routes", async () => {
  const { siteModuleRouteV1 } = await import("./bim-site-route.mjs");
  const cases = JSON.parse(readFileSync(new URL("./bim-site-routes.json", import.meta.url), "utf8"));
  using database = new Database(":memory:");
  const oracle = database.query("SELECT count(*) = 1 AND length(min(value)) = 35 AND substr(min(value), 19, 16) NOT GLOB ?1 AS valid FROM json_each(?2) WHERE value LIKE ?3");
  for (const { trees, route } of cases) {
    assert.equal(Boolean(oracle.get("*[^0-9a-f]*", JSON.stringify(trees), "%🔌️plugin-modules%").valid), route !== null);
    if (route === null) assert.throws(() => siteModuleRouteV1({ trees }));
    else assert.equal(siteModuleRouteV1({ trees }), route);
  }
});

test("narrow viewport acceptance is opt-in and requires a pinned release candidate", () => {
  assert.ok(!argumentsV1(args).scenarios.some(row => row.name === "narrow-accessibility"));
  assert.throws(() => argumentsV1([...args, "--scenario", "narrow-accessibility"]), /requires a pinned release candidate/u);
  const local = [...args, "--scenario", "narrow-accessibility", "--publication", "release", "--site", "/candidate"];
  assert.throws(() => argumentsV1(local), /requires a pinned release candidate/u);
  const parsed = argumentsV1([...local, "--candidate-pin", "b".repeat(64)]);
  assert.deepEqual(parsed.scenarios.map(row => [row.name, row.script]), [["narrow-accessibility", "bim-narrow-accessibility.ts"]]);
});

test("a full pinned release runs the narrow and short-outage browser gates", () => {
  const local = [...args, "--publication", "release", "--site", "/candidate", "--candidate-pin", "b".repeat(64)];
  const full = argumentsV1(local).scenarios.map(row => row.name);
  assert.ok(full.includes("narrow-accessibility"));
  assert.ok(full.includes("gaps-offline"));
  assert.deepEqual(argumentsV1([...local, "--scenario", "house"]).scenarios.map(row => row.name), ["house"]);
});


test("compact candidate pin is exact and only valid for a local release", () => {
  const pin="b".repeat(64), local=[...args,"--publication","release","--site","/candidate"];
  assert.equal(argumentsV1([...local,"--candidate-pin",pin])["--candidate-pin"],pin);
  for(const extra of [["--candidate-pin",pin],[...local.slice(args.length),"--candidate-pin","B".repeat(64)],["--publication","source-cut","--site","/candidate","--candidate-pin",pin],[...local.slice(args.length),"--candidate-pin",pin,"--candidate-pin",pin]]) assert.throws(()=>argumentsV1([...args,...extra]));
});

test("compact host receives receipt pin and cancellation, and closes", async () => {
 const pin="b".repeat(64),signal=new AbortController().signal;let seen,closed=0;
 const host=await openAcceptanceSiteV1({"--site":"/candidate","--candidate-pin":pin},signal,{compact:async(path,digest,received)=>{seen=[path,digest,received];return {origin:"http://127.0.0.1:1",close:async()=>{closed++;}};}});
 assert.deepEqual(seen,["/candidate",pin,signal]);await host.close();assert.equal(closed,1);
});

test("local browser environment binds independent publication and source provenance",()=>{
 const env=acceptanceBrowserEnvironmentV1({PATH:"/bin",BIM_LOCAL_SITE:"fake",BIM_PUBLICATION_MODULE:"fake"},{home:"http://localhost:1","--source-root":"/capture","--provenance":"/receipt","--publication":"release","--site":"/candidate"},"/independent/module");
 assert.equal(env.BIM_LOCAL_SITE,"1");assert.equal(env.BIM_PUBLICATION_MODULE,"/independent/module");assert.equal(env.BIM_SOURCE_ROOT,"/capture");assert.equal(env.BIM_NATIVE_PROVENANCE,"/receipt");
});


test("browser receipt route uses only a verified exact local release path", async () => {
 const { browserReceiptUrlV1 } = await import("./bim-site-route.mjs");
 assert.equal(browserReceiptUrlV1("http://localhost:3000"),"http://localhost:3000/%F0%9F%94%8C%EF%B8%8Fplugin-modules/%F0%9F%8F%AC%EF%B8%8Fbim/%F0%9F%A7%BE%EF%B8%8Freceipt.json");
 const route="/🔌️plugin-modules.1234567890abcdef/🏬️bim/";
 assert.equal(decodeURI(browserReceiptUrlV1("http://localhost:3000",route)),"http://localhost:3000"+route+"🧾️receipt.json");
 for (const bad of ["https://elsewhere/", "//elsewhere/", "/🔌️plugin-modules.1234567890ABCDEF/🏬️bim/", "/🔌️plugin-modules.1234567890abcdef/🏬️bim/../"]) assert.throws(()=>browserReceiptUrlV1("http://localhost:3000",bad));
});


test("real compact acceptance host checks receipt and serves the declared release route", async () => {
 const { createHash }=await import("node:crypto"); const { writeCandidate }=await import("./site/compact-candidate.mjs");
 const { sitePromotionReceiptTextV1 }=await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts");
 const { siteReleaseV1,browserReceiptUrlV1 }=await import("./bim-site-route.mjs"); const parent=await mkdtemp(new URL("host-runner-",lifecycleDirectory)),candidate=parent+"-candidate";
 const route="/🔌️plugin-modules.1234567890abcdef/🏬️bim/", files=[{path:"index.html",source:Buffer.from("home")},{path:"release.json",source:Buffer.from(JSON.stringify({trees:["/🔌️plugin-modules.1234567890abcdef/"]}))},{path:route.slice(1)+"🧾️receipt.json",source:Buffer.from('{"wasmSha256":"fixture"}')}];
 const rows=files.map(({path,source})=>({path,bytes:source.length,sha256:createHash("sha256").update(source).digest("hex")})).sort((a,b)=>a.path<b.path?-1:1), seal=Buffer.from(sitePromotionReceiptTextV1(rows)),pin=createHash("sha256").update(seal).digest("hex");
 let site; try { await writeCandidate(candidate,files,{seal}); await assert.rejects(openAcceptanceSiteV1({"--site":candidate,"--candidate-pin":"0".repeat(64)},new AbortController().signal)); site=await openAcceptanceSiteV1({"--site":candidate,"--candidate-pin":pin},new AbortController().signal); const release=await siteReleaseV1(site.origin);assert.equal(release.route,route);assert.equal((await (await fetch(browserReceiptUrlV1(site.origin,release.route))).json()).wasmSha256,"fixture"); }
 finally { if(site)await site.close();await rm(parent,{recursive:true,force:true});await rm(candidate,{recursive:true,force:true}); }
});

test("runner marks only pinned candidates as compact core hosts", () => {
  const fake = { BIM_COMPACT_SITE: "1" };
  const options = { "--publication": "release", "--site": "/candidate" };
  assert.equal(acceptanceBrowserEnvironmentV1(fake, options, "/module").BIM_COMPACT_SITE, undefined);
  const pinned = { ...options, "--candidate-pin": "1".repeat(64) };
  assert.equal(acceptanceBrowserEnvironmentV1({}, pinned, "/module").BIM_COMPACT_SITE, "1");
});

test("browser export checkpoints inherit only the explicitly selected independent IFC reader", () => {
  const clean = acceptanceBrowserEnvironmentV1({ BIM_IFC_READER: "installed" }, {}, "/module");
  assert.equal(clean.BIM_IFC_READER, undefined);
  const selected = acceptanceBrowserEnvironmentV1({}, { "--ifc-reader": "installed" }, "/module");
  assert.equal(selected.BIM_IFC_READER, "installed");
});

test("library handoff is selectable only for a receipt-pinned Pages candidate", () => {
  const local = [...args, "--publication", "release", "--site", resolve("candidate")];
  const pinned = [...local, "--candidate-pin", "b".repeat(64)];
  assert.ok(!argumentsV1(pinned).scenarios.some(row => row.name === "library-two-tab"));
  assert.throws(() => argumentsV1([...local, "--scenario", "library-two-tab"]), /requires a pinned release candidate/u);
  const selected = argumentsV1([...pinned, "--scenario", "library-two-tab"]);
  assert.deepEqual(selected.scenarios.map(row => [row.name, row.script]), [["library-two-tab", "bim-library-two-tab.ts"]]);
});

test("the release gate rejects a matching prototype component and wrong component identity", () => {
  const sha256 = "a".repeat(64), fixture = {
    schema: "semio.plugin.component-receipt/v1", pluginId: "bim", packageId: "semio:bim",
    profile: "release", target: "wasm32-wasip2", wasmSha256: sha256, wasmBytes: 8,
    semanticDescriptorSha256: "b".repeat(64), toolchain: "rustc 1.88.0 (" + "a".repeat(40) + ")",
    sourceTreeDigest: "c".repeat(64), provenanceSha256: "d".repeat(64),
  };
  assert.deepEqual(verifyBimReleaseReceiptV1(fixture, sha256), fixture);
  assert.throws(() => verifyBimReleaseReceiptV1({ ...fixture, profile: "prototype" }, sha256), /release component/u);
  assert.throws(() => verifyBimReleaseReceiptV1({ ...fixture, packageId: "semio:energy" }, sha256), /BIM component/u);
  assert.throws(() => verifyBimReleaseReceiptV1({ ...fixture, target: "wasm32-unknown-unknown" }, sha256));
  assert.throws(() => verifyBimReleaseReceiptV1(fixture, "0".repeat(64)), /requested build/u);
});

test("native release proof uses the governed Cargo invocation before compiler arguments", () => {
  const manifest = "/capture/component/Cargo.toml";
  const actual = {
    schema: "semio.cargo.provenance-receipt/v1", command: "repo", manifest,
    args: ["tools", "exec", "cargo", "--", "build", "--locked", "--manifest-path", manifest,
      "--profile", "release", "--message-format=json-render-diagnostics"],
    status: 0, cancelled: false,
  };
  assert.doesNotThrow(() => verifyBimReleaseInvocationV1(actual));
  const args = actual.args.slice(0, 8);
  assert.doesNotThrow(() => verifyBimReleaseInvocationV1({ ...actual, args: [...args, "--profile=release"] }));
  assert.throws(() => verifyBimReleaseInvocationV1({ ...actual, args: [...args, "--profile", "prototype"] }), /release profile/u);
  assert.throws(() => verifyBimReleaseInvocationV1({ ...actual, args: [...args, "--", "--profile", "release"] }), /release profile/u);
  assert.throws(() => verifyBimReleaseInvocationV1({ ...actual, args: [...actual.args, "--profile", "prototype"] }), /multiple profiles/u);
  assert.throws(() => verifyBimReleaseInvocationV1({ ...actual, args: ["--profile", "release"] }), /locked Cargo build/u);
  assert.throws(() => verifyBimReleaseInvocationV1({ ...actual, cancelled: true }), /successful native Cargo build/u);
});

test("Pages automation receipts are restricted to complete candidate-bound browser coverage", () => {
  const full = pagesBrowserCases.expectedScenarios;
  const proof = {candidateSha256:"a".repeat(64), componentSha256:"b".repeat(64), sourceCut:"c".repeat(64), provenanceSha256:"d".repeat(64), releaseSha256:"e".repeat(64), visualManifestSha256:"f".repeat(64), suiteSha256:"7".repeat(64), scenarios:full};
  assert.deepEqual(pagesBrowserProofV1(proof), {schema:"semio.bim.pages-browser-proof/v1", ...proof});
  using db = new Database(":memory:");
  const complete = db.query(`select (select count(*) from json_each(?1)) = (select count(*) from json_each(?2))
    and not exists(select value from json_each(?2) except select value from json_each(?1)) as ok`);
  for (const { name, scenarios, valid } of pagesBrowserCases.cases) {
    assert.equal(Boolean(complete.get(JSON.stringify(scenarios),JSON.stringify(full)).ok),valid,name);
    if (!valid) assert.throws(() => pagesBrowserProofV1({...proof,scenarios}), /full browser scenario coverage/u, name);
  }
  for (const field of ["candidateSha256","componentSha256","sourceCut","provenanceSha256","releaseSha256","visualManifestSha256","suiteSha256"]) {
    assert.throws(() => pagesBrowserProofV1({...proof,[field]:null}), /digest/u);
  }
});

test("Pages full coverage is reachable through one pinned runner invocation", () => {
  const local = [...args,"--publication","release","--site","/site","--candidate-pin","b".repeat(64),"--source-cut","c".repeat(64),"--source-origin","/origin","--guarded-build","/build.json","--guarded-build-sha256","d".repeat(64)];
  const full = [...pagesBrowserCases.expectedScenarios].sort();
  assert.deepEqual(argumentsV1([...local,"--pages-full"]).scenarios.map(row=>row.name).sort(),full);
  assert.throws(()=>argumentsV1([...args,"--pages-full"]),/pinned Pages candidate/u);
  assert.throws(()=>argumentsV1([...local,"--pages-full","--scenario","house"]),/standalone scope/u);
  assert.throws(()=>argumentsV1([...local,"--pages-full","--house-isolated","ifc"]),/standalone scope/u);
});

test("browser proof verification checks canonical pinned bytes and exact release identity", () => {
  const identities = {candidateSha256:"a".repeat(64),componentSha256:"b".repeat(64),releaseSha256:"c".repeat(64),sourceCut:"d".repeat(64),provenanceSha256:"e".repeat(64)};
  const proof = pagesBrowserProofV1({...identities,visualManifestSha256:"f".repeat(64),suiteSha256:"7".repeat(64),scenarios:pagesBrowserCases.expectedScenarios});
  const bytes = Buffer.from(JSON.stringify(proof,null,2)+"\n");
  const pin = createHash("sha256").update(bytes).digest("hex");
  assert.deepEqual(verifyPagesBrowserProofV1(bytes, pin, identities), proof);
  assert.throws(()=>verifyPagesBrowserProofV1(bytes,"0".repeat(64),identities),/digest/u);
  for (const field of Object.keys(identities)) {
    assert.throws(()=>verifyPagesBrowserProofV1(bytes,pin,{...identities,[field]:"0".repeat(64)}),/identity/u);
  }
  const tampered = Buffer.from(JSON.stringify({...proof,status:"pending"},null,2)+"\n");
  const tamperedPin = createHash("sha256").update(tampered).digest("hex");
  assert.throws(()=>verifyPagesBrowserProofV1(tampered,tamperedPin,identities),/schema/u);
});

test("the detached acceptance origin requires a pinned compact release and native cut", () => {
  using db = new Database(":memory:");
  const oracle = db.query("SELECT (?1 IS NULL OR (?1='overlay' AND ?2 AND ?3)) AS accepted");
  for (const row of originCases) {
    const origin = row.origin === "overlay" ? resolve("held-overlay") : row.origin;
    const input = [...args, "--publication", "release", "--site", resolve("candidate")];
    if (origin) input.push("--source-origin", origin);
    if (row.cut) input.push("--source-cut", "c".repeat(64));
    if (row.pin) input.push("--candidate-pin", "d".repeat(64));
    assert.equal(Boolean(oracle.get(row.origin, Number(row.cut), Number(row.pin)).accepted), row.accepted, row.label);
    if (row.accepted) assert.equal(argumentsV1(input)["--source-origin"], origin ?? undefined, row.label);
    else assert.throws(() => argumentsV1(input), undefined, row.label);
  }
});

test("split compiler provenance binds the exact cut, artifact and original receipt", () => {
  using db = new Database(":memory:");
  const oracle = db.query(`SELECT
    ?1=?2 AND ?3=?4 AND ?5=?6 AND ?7=?8 AND ?9 AND ?10 AS accepted`);
  const root = resolve("private-lane"), provenance = resolve("private-state", "cargo-provenance.json");
  const expected = { sourceCut: "a".repeat(64), provenance, digest: "b".repeat(64), component: "c".repeat(64) };
  for (const [label, change, accepted] of compilerBindingCases) {
    const build = { schema: "semio.bim.quarantined-build/v1", laneRoot: root, candidateDigest: expected.sourceCut,
      compiler: { sourceRoot: root, provenance, provenanceSha256: expected.digest, componentSha256: expected.component } };
    if (change === "laneRoot" || change === "compiler") delete build[change];
    else if (change === "candidateDigest") build.candidateDigest = "d".repeat(64);
    else if (change) build.compiler[change] = "changed";
    const compiler = build.compiler ?? {};
    const valid = oracle.get(build.candidateDigest, expected.sourceCut, compiler.provenance ?? "", expected.provenance,
      compiler.provenanceSha256 ?? "", expected.digest, compiler.componentSha256 ?? "", expected.component,
      Number(compiler.sourceRoot === root), Number(build.laneRoot === root));
    assert.equal(Boolean(valid.accepted), accepted, label);
    if (accepted) assert.equal(guardedCompilerRootV1(build, expected), root);
    else assert.throws(() => guardedCompilerRootV1(build, expected), undefined, label);
  }
});

test("full candidate acceptance requires guarded split compiler custody before work", () => {
  const local = [...args, "--publication", "release", "--site", "/site", "--candidate-pin", "b".repeat(64), "--source-cut", "c".repeat(64), "--pages-full"];
  assert.throws(() => argumentsV1(local), /guarded build/i);
  const complete = [...local, "--source-origin", "/origin", "--guarded-build", "/build.json", "--guarded-build-sha256", "d".repeat(64)];
  assert.equal(argumentsV1(complete)["--guarded-build"], "/build.json");
  for (const key of ["--source-origin", "--guarded-build", "--guarded-build-sha256"]) { const i = complete.indexOf(key); assert.throws(() => argumentsV1([...complete.slice(0,i),...complete.slice(i+2)])); }
});
