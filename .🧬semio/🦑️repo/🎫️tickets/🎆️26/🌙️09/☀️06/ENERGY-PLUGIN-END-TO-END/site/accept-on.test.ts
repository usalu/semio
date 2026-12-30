import {expect, test} from "bun:test";
import {createActor, createMachine} from "xstate";
import {mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {acceptCandidate,centralAirEvidence,CENTRAL_AIR_CHECKS,deferredWeatherEvidence,matchesReleaseAcceptance,releaseAcceptance,portableWeatherEvidence,PORTABLE_WEATHER_CHECKS,ventilationPreviewEvidence} from "./accept-on.ts";
import cases from "./accept-on.json";
import ventilationPreviewLaw from "./ventilation-preview-evidence.json";
import {ventilationDesignDocument} from "../acceptance/scenarios/79c-ventilation-preview.ts";
import {ANY} from "../acceptance/model.ts";
import evidenceCases from "./central-air-evidence.json";
import reportSchema from "./central-air-report.schema.json";
import Ajv from "ajv";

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
      mobileCamera: {on: {pass: "fileDrop", fail: "ended"}},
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
      mobileCamera: gate("mobileCamera"), fileDrop: gate("fileDrop"), offline: gate("offline"), resume: gate("resume"),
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

test("staging refuses a receipt from before the deferred EPW gate", () => {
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
  } finally { rmSync(root, {recursive: true, force: true}); }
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
  const checks = ventilationPreviewLaw.checks.map(id => ({scenario: ventilationPreviewLaw.scenario, id, result: "pass", ok: true}));
  const report = {failed: 0, missing: 0, checks};
  expect(ventilationPreviewEvidence(report)).toBe(true);
  for (const id of ventilationPreviewLaw.checks) {
    expect(ventilationPreviewEvidence({...report, checks: checks.filter(check => check.id !== id)})).toBe(false);
    expect(ventilationPreviewEvidence({...report, checks: checks.map(check => check.id === id ? {...check, scenario: "central-air"} : check)})).toBe(false);
  }
  expect(ventilationPreviewEvidence({...report, failed: 1})).toBe(false);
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
