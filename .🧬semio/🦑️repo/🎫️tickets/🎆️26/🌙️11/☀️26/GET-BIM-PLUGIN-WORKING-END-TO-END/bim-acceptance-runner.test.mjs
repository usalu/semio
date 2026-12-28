import assert from "node:assert/strict";
import { test } from "node:test";
import { Server } from "node:http";
import { readFileSync } from "node:fs";
import { mkdir, mkdtemp, readFile, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { Database } from "bun:sqlite";
import executionCases from "./bim-acceptance-runtime.json" with { type: "json" };
import provenanceCases from "./bim-acceptance-provenance.json" with { type: "json" };
import { acceptanceRuntimeV1, acceptanceEvidenceV1, argumentsV1, houseExportPhasesV1, ifcOracleArgsV1, main, provenanceInputsV1, publicationModuleV1, run, runScenariosV1, scenarioEnvironmentV1, scenarioOutputV1, scenariosV1, validateManifestV1, verifyBimCompilerArtifactV1, withAcceptanceSourceCutV1 } from "./bim-acceptance-runner.mjs";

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
  assert.deepEqual(scenariosV1.map(({ name, oracle }) => [name, oracle]), [["house-viewer", undefined], ["house", "house"], ["office", "office"], ["demo-edited", "demoEdited"], ["model-from-scratch", undefined], ["small-house", undefined], ["documents", undefined], ["gaps-editing", undefined], ["gaps-views", undefined], ["gaps-groups", undefined], ["gaps-annotations", undefined], ["gaps-files", undefined], ["gaps-large-ifc", undefined]]);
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
  assert.deepEqual(argumentsV1(args).scenarios.map(row => row.name), scenariosV1.map(row => row.name));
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
