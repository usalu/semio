import { expect, test } from "bun:test";
import { CargoProvenanceGateV1 } from "../🟦️.ts";
import scenarios from "./scenarios.json" with { type: "json" };

test("provenance observation excludes producers and cannot be starved by later arrivals", async () => {
  for (const scenario of scenarios) {
    const gate = new CargoProvenanceGateV1();
    const granted: string[] = [];
    const releases = new Map<string, () => void>();
    for (const request of scenario.requests) {
      const mode = request.mode === "producer" ? "producer" : "observation";
      void gate.acquire(mode).then((release) => {
        releases.set(request.id, release);
        granted.push(request.id);
      });
    }
    await Promise.resolve();
    expect(granted, scenario.name).toEqual(scenario.first);
    for (const [id, expected] of scenario.releases as [string, string[]][]) {
      releases.get(id)!();
      releases.get(id)!();
      await Promise.resolve();
      expect(granted, scenario.name).toEqual(expected);
    }
  }
});

test("cancelled observation releases the next compatible producer", async () => {
  const gate = new CargoProvenanceGateV1();
  const release = await gate.acquire("producer");
  const controller = new AbortController();
  const observation = gate.acquire("observation", controller.signal);
  const next = gate.acquire("producer");
  controller.abort(new Error("cancelled"));
  await expect(observation).rejects.toThrow("cancelled");
  (await next)();
  release();
});
