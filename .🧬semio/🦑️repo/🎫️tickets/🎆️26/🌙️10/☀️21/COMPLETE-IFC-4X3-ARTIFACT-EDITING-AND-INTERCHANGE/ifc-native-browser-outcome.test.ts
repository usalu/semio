/** 🧪 Verifies that an IFC release receipt requires all intended browser journeys. */
import { expect, test } from "bun:test";
import fixture from "./ifc-native-browser-outcome-cases.json";
import { ifcBrowserJourneyPatternV1, requireIfcBrowserOutcome } from "./ifc-native-browser-outcome.ts";

const passed = { status: "passed", retry: 0 };
const normal = { expectedStatus: "passed", status: "expected", projectName: "chromium", results: [passed] };

for (const vector of fixture.cases) test(vector.name, () => {
  const specs = fixture.titles.map(title => ({ title, ok: true, tests: [structuredClone(normal)] }));
  const cases = specs[0].tests;
  const german = specs.splice(1, 1);
  const report = { specs: [], suites: [{ specs, suites: [{ specs: german }] }], errors: [] as { message: string }[] };
  switch (vector.mutation) {
    case "missing": specs.pop(); break;
    case "missing-localized": german.pop(); break;
    case "skipped": cases[0].status = "skipped"; cases[0].results[0].status = "skipped"; break;
    case "extra": specs.push({ title: "another geometry case", ok: true, tests: [normal] }); break;
    case "substitution": specs[0].title = "another geometry case"; break;
    case "retry": cases[0].status = "flaky"; cases[0].results = [{ status: "failed", retry: 0 }, { status: "passed", retry: 1 }]; break;
    case "project": cases.push({ ...normal, projectName: "webkit" }); break;
    case "error": report.errors.push({ message: "Global teardown failure" }); break;
  }
  if (vector.accepted) expect(requireIfcBrowserOutcome(report, fixture.titles)).toBe(fixture.titles.length);
  else expect(() => requireIfcBrowserOutcome(report, fixture.titles)).toThrow();
});

test("the Pages gate requires IFCZIP, cross-edition routing and kept edit history", () => {
  expect(fixture.titles).toContain("opens and saves IFCZIP through the mounted IFC file commands");
  expect(fixture.titles).toContain("opens the declared IFC edition from another active IFC editor");
  expect(fixture.titles).toContain("reopens the same kept IFC artifact and traverses its new edit history");
});

test("the journey selector escapes regex syntax and anchors the qualified title", () => {
  const pattern = new RegExp(ifcBrowserJourneyPatternV1(["IFC (A+B)"]),"u");
  expect(pattern.test("chromium › IFC (A+B)")).toBe(true);
  expect(pattern.test("chromium › IFC AAB")).toBe(false);
  expect(pattern.test("chromium › IFC (A+B) copy")).toBe(false);
  expect(() => ifcBrowserJourneyPatternV1(["same","same"])).toThrow();
});
