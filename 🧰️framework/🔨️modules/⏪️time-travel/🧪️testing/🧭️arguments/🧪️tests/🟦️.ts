import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { configure, routeUrl } from "../🟦️.ts";
import { setRenderer, setScenario, setServeOrigin, setUniversalRoute } from "../../🧠️state/🟦️.ts";
import type { TimeTravelScenarioV1 } from "../../🧩️scenario/🟦️.ts";
import cases from "./🔣️.json";

test("scenario navigation preserves the declared route at the configured origin", () => {
  setRenderer("react");
  try {
    for (const row of cases) {
      setScenario({ variant: row.variant, defaultServes: { react: row.scenario, wgpu: row.scenario } } as TimeTravelScenarioV1);
      setServeOrigin(row.origin);
      setUniversalRoute(row.universal);
      const dom = new JSDOM("", { url: row.expected });
      try { expect(routeUrl()).toBe(dom.window.location.href); } finally { dom.window.close(); }
    }
  } finally { setScenario(undefined); setUniversalRoute(null); }
});

test("serve overrides the origin while universal serves remain exact", () => {
  const directory = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_ROOT ?? tmpdir(), "scenario-route-"));
  const scenario = { variant: "cad", defaultServes: { react: cases[1]!.scenario, wgpu: cases[1]!.scenario } } as TimeTravelScenarioV1;
  try {
    configure(["--serve", "http://127.0.0.1:8080/ignored?x=1"], directory, new AbortController().signal, scenario);
    expect(routeUrl()).toBe(cases[1]!.expected);
    configure(["--universal", "--serve", cases[2]!.universal!], directory, new AbortController().signal, scenario);
    expect(routeUrl()).toBe(cases[2]!.universal);
  } finally { setScenario(undefined); setUniversalRoute(null); rmSync(directory, { recursive: true, force: true }); }
});
