import { test, expect } from "bun:test";
import roster from "./journey-step-roster.json";
import { validateVerdicts } from "./functional-artifact-binding.ts";

for (const [suite, steps] of Object.entries(roster)) test(`${suite} requires the ordered bilingual roster`, () => {
  const rows = ["en", "de"].flatMap(language => steps.map(step => ({ step: `${language}: ${step}`, pass: true, evidence: {} })));
  expect(() => validateVerdicts(rows, suite)).not.toThrow();
  expect(() => validateVerdicts(rows.slice(1), suite)).toThrow();
  expect(() => validateVerdicts([...rows, rows[0]], suite)).toThrow();
  const swapped = [...rows]; [swapped[0], swapped[1]] = [swapped[1], swapped[0]];
  expect(() => validateVerdicts(swapped, suite)).toThrow();
  expect(() => validateVerdicts(rows, "unknown")).toThrow();
});

test("generic collaboration Hub validation remains available", () => {
  expect(() => validateVerdicts([{ step: "en: hub", pass: true, evidence: {} }, { step: "de: hub", pass: true, evidence: {} }])).not.toThrow();
});

test("managed and hub collaboration variants require their own complete roster", async () => {
  const hub = (await import("./journey-hub-step-roster.json")).default;
  for (const [env, expected] of [
    [{ SOURCING_HUB_SERVE_URL: "http://localhost" }, [...roster.collaboration, ...hub.filter(step => !step.startsWith("hub: both browsers execute") && !step.startsWith("link:"))]],
    [{ SOURCING_HUB_SERVE_URL: "http://localhost", SOURCING_RELAY_CONTROL: "http://localhost" }, [...roster.collaboration, ...hub.filter(step => !step.startsWith("hub: both browsers execute"))]],
    [{ SOURCING_HUB_SERVE_URL: "http://localhost", SOURCING_HUB_ONLY: "1", SOURCING_RELAY_CONTROL: "http://localhost" }, hub],
  ] as const) {
    const rows = ["en", "de"].flatMap(language => expected.map(step => ({ step: `${language}: ${step}`, pass: true, evidence: {} })));
    expect(() => validateVerdicts(rows, "collaboration", env)).not.toThrow();
    expect(() => validateVerdicts(rows.slice(1), "collaboration", env)).toThrow();
  }
});

test("hub-only requires actual serve and relay configuration", () => {
  const rows = ["en: hub", "de: hub"].map(step => ({ step, pass: true, evidence: {} }));
  expect(() => validateVerdicts(rows, "collaboration", { SOURCING_HUB_ONLY: "1" })).toThrow();
});
