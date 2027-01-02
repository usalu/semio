import { expect, test } from "bun:test";
import { runBimCombinedAcceptanceV1 } from "./bim-combined-release-handoff.ts";
import { bimCombinedScheduleIntentV1 } from "./bim-final-source.ts";

const sourcePin = "1".repeat(64), candidatePin = "2".repeat(64), buildPin = "3".repeat(64);
const artifact = { candidatePin, build: { pin: buildPin }, sourceCut: "4".repeat(64), componentSha256: "5".repeat(64), releaseSha256: "6".repeat(64), suiteProfile: "schedule-outline" as const };
const pointer = { path: "/test/proof.json", pin: "a".repeat(64) };

test("combined evidence requires the schedule profile and authorizes only the exact candidate", async () => {
  const calls: string[] = [];
  const input = { root: "/test", sourcePin, signal: AbortSignal.timeout(10000) };
  const ports = {
    async artifacts(pin: string, intent: string) { calls.push("build"); expect(pin).toBe(sourcePin); expect(intent).toBe(bimCombinedScheduleIntentV1); return artifact; },
    async ifc() { calls.push("ifc"); return pointer; },
    async route() { calls.push("route"); return pointer; },
    async evidence(pin: string) { calls.push("review"); expect(pin).toBe(sourcePin); },
  };
  expect(await runBimCombinedAcceptanceV1(input, ports)).toMatchObject({ sourcePin, candidatePin, buildPin, ifc: pointer, route: pointer });
  expect(calls).toEqual(["build", "ifc", "route", "review"]);
  await expect(runBimCombinedAcceptanceV1(input, {
    ...ports, artifacts: async () => ({ ...artifact, suiteProfile: "standard" }),
  })).rejects.toThrow("schedule-outline");
  expect(calls).toHaveLength(4);
  await expect(runBimCombinedAcceptanceV1(input, {
    ...ports, route: async () => { throw Error("missing scope"); },
  })).rejects.toThrow("missing scope");
  expect(calls.slice(4)).toEqual(["build", "ifc"]);
});
