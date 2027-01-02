import {Database} from "bun:sqlite";
import {expect, test} from "bun:test";
import {createActor, createMachine} from "xstate";
import {mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {accessibilityEvidence,acceptCandidate,centralAirEvidence,CENTRAL_AIR_CHECKS,deferredWeatherEvidence,energyPlusAirflowEvidence,energyPlusOpeningEvidence,resultsCadenceEvidence,RESULTS_CADENCE_CHECKS,RESULTS_VARIATION_CHECKS,gbxmlRootEvidence,matchesReleaseAcceptance,nativeJsonEvidence,releaseAcceptance,portableWeatherEvidence,PORTABLE_WEATHER_CHECKS,storedVersionCopyEvidence,ventilationPreviewEvidence} from "./accept-on.ts";
import cases from "./accept-on.json";
import scenarioInventory from "../acceptance/scenario-inventory.json" with {type: "json"};
import {completeReleaseScenarioEvidence} from "../acceptance/scenario-inventory.ts";
import ventilationPreviewLaw from "./ventilation-preview-evidence.json";
import ventilationEditHistoryLaw from "./ventilation-edit-history-evidence.json";
import storedVersionCopyLaw from "./stored-version-copy-evidence.json";
import gbxmlRootLaw from "./gbxml-root-route-evidence.json";
import energyPlusOpeningLaw from "./energyplus-opening-evidence.json";
import energyPlusAirflowLaw from "./energyplus-airflow-evidence.json";
import nativeJsonLaw from "./native-json-route-evidence.json";
import chartTouchLaw from "./chart-touch-evidence.json";
import {ventilationDesignDocument} from "../acceptance/scenarios/79c-ventilation-preview.ts";
import {ANY} from "../acceptance/model.ts";
import evidenceCases from "./central-air-evidence.json";
import reportSchema from "./central-air-report.schema.json";
import Ajv from "ajv";
import accessibility from "../acceptance/accessibility-viewports.json";
import accessibilityCases from "./accessibility-evidence.json";

test.each(cases)("respects the exit status of the release gates %#", async row => {
  const calls: string[] = [];
  const machine = createActor(createMachine({
    initial: row.focused && row.skipFirst ? "suite" : "first",
    states: {
      first: {on: {pass: "suite", fail: "ended"}},
      suite: {on: {pass: row.focused ? "ended" : "deferredWeather", fail: "ended"}},
      deferredWeather: {on: {pass: "portableWeather", fail: "ended"}},
      portableWeather: {on: {pass: "centralAir", fail: "ended"}},
      centralAir: {on: {pass: "timings", fail: "ended"}},
      timings: {on: {pass: "matrix", fail: "ended"}},
      matrix: {on: {pass: "accessibility", fail: "ended"}},
      accessibility: {on: {pass: "mobileCamera", fail: "ended"}},
      mobileCamera: {on: {pass: "windowShade", fail: "ended"}},
      windowShade: {on: {pass: "fileDrop", fail: "ended"}},
      fileDrop: {on: {pass: "offline", fail: "ended"}},
      offline: {on: {pass: "resume", fail: "ended"}},
      resume: {on: {pass: "ended", fail: "ended"}},
      ended: {type: "final"},
    },
  })).start();
  const gate = (state: string) => async () => {
    const status = (row.statuses as Readonly<Record<string, number>>)[state] ?? 0;
    calls.push(state);
    expect(machine.getSnapshot().value).toBe(state);
    machine.send({type: status === 0 ? "pass" : "fail"});
    return status;
  };
  try {
    const result = await acceptCandidate(row.focused, row.skipFirst, {
      first: gate("first"), suite: gate("suite"), deferredWeather: gate("deferredWeather"), portableWeather: gate("portableWeather"), centralAir: gate("centralAir"), timings: gate("timings"), matrix: gate("matrix"), accessibility: gate("accessibility"),
      mobileCamera: gate("mobileCamera"), windowShade: gate("windowShade"), fileDrop: gate("fileDrop"), offline: gate("offline"), resume: gate("resume"),
    });
    expect(result).toBe(row.exit);
    expect(calls).toEqual(row.calls);
    expect(machine.getSnapshot().status).toBe("done");
  } finally { machine.stop(); }
});

test("release requires both origin observations from the imported-weather scenario", () => {
  const checks = ["Stdio cores stay deferred until EPW selection","EPW selection requests the binary core from the origin"]
    .map(id => ({scenario: "imported-weather", id, result: "pass", ok: true}));
  expect(deferredWeatherEvidence({failed: 0, missing: 0, checks})).toBe(true);
  for (const check of checks) {
    const other = checks.filter(row => row !== check);
    expect(deferredWeatherEvidence({failed: 0, missing: 0, checks: other})).toBe(false);
    expect(deferredWeatherEvidence({failed: 0, missing: 0, checks: [...other, {...check, scenario: "portable-weather"}]})).toBe(false);
  }
});

test("staging refuses older browser evidence receipts", () => {
  const generated = join(import.meta.dirname, "..", "🗑️generated");
  mkdirSync(generated, {recursive: true});
  const root = mkdtempSync(join(generated, "accept-deferred-"));
  try {
    for (const name of ["storage-worker.js", "release.json", "404.html", "index.html", ".nojekyll"]) writeFileSync(join(root, name), name);
    const expected = releaseAcceptance(root);
    const previous = {...expected, version: 5, passed: expected.passed.filter(gate => gate !== "deferredWeather")};
    expect(matchesReleaseAcceptance(expected, expected)).toBe(true);
    expect(matchesReleaseAcceptance(previous as typeof expected, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 5}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 6}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 7}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 8}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 9}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 10}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 15}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 16}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 17}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 18}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 19}, expected)).toBe(false);
    expect(matchesReleaseAcceptance({...expected, version: 20}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 21}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 22}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 23}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 24}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 25}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 26}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 29}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 30}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 31}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, version: 34}, expected)).toBe(false);
  expect(expected.version).toBe(39);
  expect(matchesReleaseAcceptance({...expected, version: 38}, expected)).toBe(false);
  expect(expected.checks).toEqual(scenarioInventory.flatMap(({id, requiredChecks}) =>
    (requiredChecks ?? []).map(check => [id, check])));
  expect(matchesReleaseAcceptance({...expected, version: 37}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, checks: expected.checks.slice(1)}, expected)).toBe(false);
  expect(expected.scenarios).toEqual(scenarioInventory.map(({id}) => id));
  expect(expected.scenarios).toHaveLength(60);
  expect(matchesReleaseAcceptance({...expected, version: 36}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, scenarios: undefined} as typeof expected, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, scenarios: expected.scenarios.filter(id => id !== "visibility")}, expected)).toBe(false);
  expect(matchesReleaseAcceptance({...expected, scenarios: expected.scenarios.map(id => id === "visibility" ? "boot" : id)}, expected)).toBe(false);
  } finally { rmSync(root, {recursive: true, force: true}); }
});

test("full browser evidence refuses a missing or substituted scenario", () => {
  const required = scenarioInventory.flatMap(({id, requiredChecks}) => (requiredChecks ?? []).map(check => [id, check]));
  const checks = scenarioInventory.flatMap(({id: scenario, requiredChecks}) =>
    ["first observation", ...(requiredChecks ?? []), "second observation"].map(id => ({
      scenario, id, result: "pass", ok: true,
    })));
  const report = (rows = checks, scope = "full") =>
    ({execution: {scope}, failed: 0, missing: 0, passed: rows.length, checks: rows});
  using db = new Database(":memory:");
  const observed = db.query("SELECT COUNT(DISTINCT value ->> 'scenario') AS count FROM json_each(?1)");
  const omitted = checks.filter(check => check.scenario !== "visibility");
  expect(observed.get(JSON.stringify(checks))).toEqual({count: 60});
  expect(observed.get(JSON.stringify(omitted))).toEqual({count: 59});
  expect(completeReleaseScenarioEvidence(report())).toBe(true);
  for (const id of ["600 meters belong to the finalized run", "900 meters belong to the finalized run"]) {
    const stale = checks.map(row => row.scenario === "run" && row.id === id ? {...row, id: "meters shown somewhere"} : row);
    expect(completeReleaseScenarioEvidence(report(stale))).toBe(false);
  }
  const absentOutcome = checks.filter(check => check.scenario !== "run" || check.id !== "the same run acknowledges cancellation");
  const witnessed = db.query(`SELECT COUNT(*) AS count FROM json_each(?1) wanted WHERE EXISTS (
    SELECT 1 FROM json_each(?2) rows WHERE rows.value ->> 'scenario' = wanted.value ->> 0
      AND rows.value ->> 'id' = wanted.value ->> 1
  )`);
  expect(witnessed.get(JSON.stringify(required), JSON.stringify(checks))).toEqual({count: 15});
  expect(observed.get(JSON.stringify(absentOutcome))).toEqual({count: 60});
  expect(witnessed.get(JSON.stringify(required), JSON.stringify(absentOutcome))).toEqual({count: 14});
  expect(completeReleaseScenarioEvidence(report(absentOutcome))).toBe(false);
  const duplicated = checks.find(check => check.scenario === "run" && check.id === "the same run acknowledges cancellation")!;
  expect(completeReleaseScenarioEvidence(report([...checks, duplicated]))).toBe(false);
  expect(completeReleaseScenarioEvidence(report(absentOutcome.map(check =>
    check.scenario === "boot" && check.id === "first observation"
      ? {...check, id: "the same run acknowledges cancellation"} : check)))).toBe(false);
  expect(completeReleaseScenarioEvidence(report(omitted))).toBe(false);
  expect(completeReleaseScenarioEvidence(report(checks.map(check =>
    check.scenario === "visibility" ? {...check, scenario: "unexpected"} : check)))).toBe(false);
  expect(completeReleaseScenarioEvidence(report(checks, "focused"))).toBe(false);
  expect(completeReleaseScenarioEvidence(report(checks.map((check, index) =>
    index === 0 ? {...check, ok: false} : check)))).toBe(false);
  expect(completeReleaseScenarioEvidence({...report(), passed: 0})).toBe(false);
});

test("the portable weather receipt requires every browser outcome", () => {
  const checks = PORTABLE_WEATHER_CHECKS.map(id => ({scenario: "portable-weather", id, result: "pass", ok: true}));
  const report = {failed: 0, missing: 0, checks};
  expect(portableWeatherEvidence(report)).toBe(true);
  for (const id of PORTABLE_WEATHER_CHECKS) {
    expect(portableWeatherEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
    expect(portableWeatherEvidence({...report, checks: checks.map(check => check.id === id ? {...check, scenario: "central-air"} : check)})).toBe(false);
  }
  expect(portableWeatherEvidence({...report, missing: 1})).toBe(false);
});

test("the strict central-air evidence agrees with its independent report schema",()=>{
 const validate=new Ajv({strict:false}).compile(reportSchema);
 expect(CENTRAL_AIR_CHECKS).toEqual(evidenceCases.ids);
 const air = [...evidenceCases.ids, ...evidenceCases.weatherAndDisclosure].map(id => ({scenario:"central-air", id, result:"pass", ok:true}));
 const exchange = evidenceCases.exchange.map(id => ({scenario:"central-air-exchange", id, result:"pass", ok:true}));
 const report = {failed:0, missing:0, checks:[...air, ...exchange]};
 for (const row of evidenceCases.cases) {
  const checks = report.checks.filter(({id}) => id !== row.omit).map(check => check.id === row.fail ? {...check, result:"FAIL", ok:false} : check);
  const example = {failed:row.failed, missing:row.missing, checks};
  expect(centralAirEvidence(example)).toBe(row.valid);
  expect(validate(example)).toBe(row.valid);
 }
 for (const id of [...evidenceCases.weatherAndDisclosure, ...evidenceCases.exchange]) {
  const absent = {...report, checks:report.checks.filter(check => check.id !== id)};
  const misplaced = {...report, checks:report.checks.map(check => check.id === id ? {...check, scenario:"unrelated"} : check)};
  for (const invalid of [absent, misplaced]) {
   expect(centralAirEvidence(invalid)).toBe(false);
   expect(validate(invalid)).toBe(false);
  }
 }
});

test("release requires the actual bilingual ventilation preview checks", () => {
  const checks = [ventilationPreviewLaw, ventilationEditHistoryLaw].flatMap(law =>
    law.checks.map(id => ({scenario: law.scenario, id, result: "pass", ok: true})));
  const report = {failed: 0, missing: 0, checks};
  expect(ventilationPreviewEvidence(report)).toBe(true);
  for (const {id} of checks) {
    expect(ventilationPreviewEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
    expect(ventilationPreviewEvidence({...report, checks: checks.map(check => check.id === id ? {...check, scenario: "central-air"} : check)})).toBe(false);
  }
  expect(ventilationPreviewEvidence({...report, failed: 1})).toBe(false);
});

test("release requires the actual stored-version copy browser checks", () => {
  const {scenario, checks: required} = storedVersionCopyLaw;
  const checks = required.map(id => ({scenario, id, result: "pass", ok: true}));
  const report = {failed: 0, missing: 0, checks};
  expect(storedVersionCopyEvidence(report)).toBe(true);
  for (const {id} of checks) {
    expect(storedVersionCopyEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
    expect(storedVersionCopyEvidence({...report, checks: checks.map(check =>
      check.id === id ? {...check, scenario: "checkpoint-recovery"} : check)})).toBe(false);
    expect(storedVersionCopyEvidence({...report, checks: checks.map(check =>
      check.id === id ? {...check, result: "fail", ok: false} : check)})).toBe(false);
  }
  expect(storedVersionCopyEvidence({...report, missing: 1})).toBe(false);
});

test("the release requires qualified and UTF-16 gbXML, typed receipts, door preview and round trip, and localized refusals", () => {
  const {scenario, checks: required} = gbxmlRootLaw;
  const checks = required.map(id => ({scenario, id, result: "pass", ok: true}));
  const report = {failed: 0, missing: 0, checks};
  expect(gbxmlRootEvidence(report)).toBe(true);
  for (const {id} of checks) {
    expect(gbxmlRootEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
    expect(gbxmlRootEvidence({...report, checks: checks.map(check =>
      check.id === id ? {...check, scenario: "notice-probe"} : check)})).toBe(false);
    expect(gbxmlRootEvidence({...report, checks: checks.map(check =>
      check.id === id ? {...check, result: "fail", ok: false} : check)})).toBe(false);
  }
  expect(gbxmlRootEvidence({...report, failed: 1})).toBe(false);
});

test("the release requires all bilingual EnergyPlus door omission observations", () => {
  const {scenario, checks: required} = energyPlusOpeningLaw;
  const checks = required.map(id => ({scenario, id, result: "pass", ok: true}));
  const report = {failed: 0, missing: 0, checks};
  expect(energyPlusOpeningEvidence(report)).toBe(true);
  for (const id of required) {
    expect(energyPlusOpeningEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
  }
});


test("the release requires bilingual airflow import and authored history evidence", () => {
  const {scenario, checks: required} = energyPlusAirflowLaw;
  const checks = required.map(id => ({scenario, id, result: "pass", ok: true}));
  const report = {failed: 0, missing: 0, checks};
  expect(energyPlusAirflowEvidence(report)).toBe(true);
  for (const id of required) {
    expect(energyPlusAirflowEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
  }
  expect(energyPlusAirflowEvidence({...report, checks: [...checks, checks[0]]})).toBe(false);
  expect(energyPlusAirflowEvidence({...report, checks: checks.map(check => ({...check, scenario: "exchange"}))})).toBe(false);
});

test("the release requires both cadence charts and the dedicated CSV check", () => {
  const checks = [...RESULTS_CADENCE_CHECKS.map(id => ({scenario: "resultsrun", id, result: "pass", ok: true})), ...RESULTS_VARIATION_CHECKS.map(id => ({scenario: "results", id, result: "pass", ok: true}))];
  const report = {failed: 0, missing: 0, checks};
  expect(resultsCadenceEvidence(report)).toBe(true);
  for (const id of RESULTS_CADENCE_CHECKS) {
    expect(resultsCadenceEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
  }
  expect(resultsCadenceEvidence({...report, checks: [...checks, checks[0]]})).toBe(false);
});

test("the release requires native Energy JSON to open the authored model", () => {
  const {scenario, checks: required} = nativeJsonLaw;
  const checks = required.map(id => ({scenario, id, result: "pass", ok: true}));
  const report = {failed: 0, missing: 0, checks};
  expect(nativeJsonEvidence(report)).toBe(true);
  for (const {id} of checks) {
    expect(nativeJsonEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
    expect(nativeJsonEvidence({...report, checks: checks.map(check =>
      check.id === id ? {...check, scenario: "central-air-exchange"} : check)})).toBe(false);
  }
  expect(nativeJsonEvidence({...report, failed: 1})).toBe(false);
});

test("the browser receipt requires one unambiguous exact observation for each required check", async () => {
  const fixtures = await Bun.file(join(import.meta.dirname, "release-check-identity.json")).json();
  const {chartTouchEvidence} = await import("./accept-on.ts");
  const laws = [[nativeJsonLaw, nativeJsonEvidence], [chartTouchLaw, chartTouchEvidence]] as const;
  const database = new Database(":memory:");
  try {
    const verdict = database.query(`
      SELECT NOT EXISTS (
        SELECT 1 FROM json_each($required) AS wanted
        LEFT JOIN json_each($rows) AS observed
          ON observed.value ->> '$.scenario' = $scenario
          AND observed.value ->> '$.id' = wanted.value
        GROUP BY wanted.value
        HAVING count(observed.value) != 1
          OR max(observed.value ->> '$.result' = 'pass' AND json_type(observed.value, '$.ok') = 'true') != 1
      ) AS accepted
    `);
    for (const [law, evidence] of laws) {
      expect(typeof evidence).toBe("function");
      const checks = law.checks.map(id => ({scenario: law.scenario, id, result: "pass", ok: true}));
      for (const fixture of fixtures) {
        const row = {...checks[0]!, ...fixture.observation};
        const rows = fixture.observation ? [...checks, row] : checks;
        const oracle = verdict.get({$required: JSON.stringify(law.checks), $scenario: law.scenario, $rows: JSON.stringify(rows)}) as {accepted: number};
        expect(Boolean(oracle.accepted), fixture.label).toBe(fixture.accepted);
        expect(evidence({failed: 0, missing: 0, checks: rows}), fixture.label).toBe(fixture.accepted);
      }
      for (const check of checks) {
        const rows = checks.filter(row => row !== check);
        const oracle = verdict.get({$required: JSON.stringify(law.checks), $scenario: law.scenario, $rows: JSON.stringify(rows)}) as {accepted: number};
        expect(Boolean(oracle.accepted), check.id).toBe(false);
        expect(evidence({failed: 0, missing: 0, checks: rows}), check.id).toBe(false);
      }
    }
  } finally { database.close(); }
});

test("the ventilation chooser receives the canonical Energy snapshot", async () => {
  const snapshot = join(ANY, "🧬️schema", "📸️snapshot");
  const artifact = "🧰️framework/🔨️modules/🧬️schema/🗿️artifact-reference";
  const ajv = new Ajv({strict: false});
  for (const path of [
    join(artifact, "🔣️.json"),
    join(artifact, "📦️blob", "🧬️schema", "🔣️.json"),
    join(artifact, "🔗️link", "🧬️schema", "🔣️.json"),
    join(snapshot, "⚡️model", "🔣️.json"),
    join(snapshot, "🌧️portable-weather", "🔣️.json"),
  ]) ajv.addSchema(await Bun.file(path).json());
  const validate = ajv.compile(await Bun.file(join(snapshot, "🔣️.json")).json());
  const document = await ventilationDesignDocument();
  expect(validate(document)).toBe(true);
  expect(validate(document.model)).toBe(false);
  expect(document.model.mechanical_ventilations[0]).toMatchObject({
    id: 64, fan_delta_pressure_pa: 300, fan_total_efficiency: 0.6,
  });
});

test.each(accessibilityCases)("validates accessibility evidence for $id", ({change, accepted}) => {
  const report = accessibility.languages.flatMap(({language}) => accessibility.views.map(view => ({
    language,
    view,
    violations: [] as string[],
    previewFocus: view === "editor" ? Object.fromEntries(accessibility.previewFocusChecks.map(key => [key, true])) : undefined,
  })));
  const last = report.at(-1)!;
  if (change === "missing") report.pop();
  if (change === "duplicate") report.push(last);
  if (change === "violation") last.violations.push("button-name");
  if (change === "probeMissing") report.find(row => row.language === "de" && row.view === "editor")!.previewFocus = undefined;
  if (accessibility.previewFocusChecks.includes(change)) report[0]!.previewFocus![change] = false;

  using db = new Database(":memory:");
  db.exec("CREATE TABLE expected (language TEXT, view TEXT); CREATE TABLE report (language TEXT, view TEXT, violations INTEGER, complete INTEGER)");
  const expected = db.query("INSERT INTO expected VALUES (?, ?)");
  const observed = db.query("INSERT INTO report VALUES (?, ?, ?, ?)");
  for (const {language} of accessibility.languages) for (const view of accessibility.views) expected.run(language, view);
  for (const row of report) {
    const complete = row.view !== "editor" || accessibility.previewFocusChecks.every(key => row.previewFocus?.[key] === true);
    observed.run(row.language, row.view, row.violations.length, +complete);
  }
  const decision = db.query(`SELECT
    (SELECT COUNT(*) FROM expected) = (SELECT COUNT(*) FROM report)
    AND NOT EXISTS (
      SELECT e.language, e.view FROM expected e LEFT JOIN report r ON r.language = e.language AND r.view = e.view AND r.violations = 0 AND r.complete = 1
      GROUP BY e.language, e.view HAVING COUNT(r.language) <> 1
    ) AS accepted`).get();
  expect(decision).toEqual({accepted: +accepted});
  expect(accessibilityEvidence(report)).toBe(accepted);
});

test("cadence receipt requires public authoring and variation preview observations",()=>{
 const cadence=RESULTS_CADENCE_CHECKS.map(id=>({scenario:"resultsrun",id,result:"pass",ok:true}));
 const authored=["output authoring: add hourly","output authoring: daily edit retained","output authoring: add second same-key hourly","output authoring: English titles distinguish cadence","output authoring: German titles distinguish cadence","output authoring: delete is localized","output authoring: delete retains only daily","output authoring: undo restores both","output authoring: redo deletes only hourly"];
 const variation=["variation preview lists baseline and ordered settings","variation input validation removes rows","variation preview is German and retains the plan"];
 const checks=[...cadence,...authored.filter(id=>!RESULTS_CADENCE_CHECKS.includes(id)).map(id=>({scenario:"resultsrun",id,result:"pass",ok:true})),...variation.map(id=>({scenario:"results",id,result:"pass",ok:true}))];
 const report={failed:0,missing:0,checks};expect(resultsCadenceEvidence(report)).toBe(true);
 for(const id of [...authored,...variation])expect(resultsCadenceEvidence({...report,checks:checks.filter(row=>row.id!==id)})).toBe(false);
});
