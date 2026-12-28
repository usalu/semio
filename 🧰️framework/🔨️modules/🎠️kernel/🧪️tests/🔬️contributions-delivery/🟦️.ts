import { describe, expect, it } from "vitest";
import { publishProgramContributionsInstalledV1 as exportedPublish, subscribeProgramContributionsInstalledV1 as exportedSubscribe } from "../../📦️packages/🟦️typescript/🟦️.ts";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { appCommandTakesUnitRun, CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES, contributionRefusalNotice, publishProgramContributionsInstalledV1, splitContributionsPack, subscribeProgramContributionsInstalledV1, type ProgramContributionsInstalledV1 } from "../../🧾️contributions-json/🟦️.ts";

type Case = { readonly name: string; readonly cap: number; readonly entries: readonly [string, string, string, number][]; readonly units: readonly number[][]; readonly refused: readonly string[] };
const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(here, "../../🧾️contributions-json/🧪️tests/🧫️fixtures/🔣️.json"), "utf8")) as { frameBytes: number; cases: Case[] };
const entryText = ([pluginId, topic, fill, count]: Case["entries"][number]) => JSON.stringify({ pluginId, topicContribution: { topic, payload: { pad: fill.repeat(count) } } });
const commandWire = (json: string) => Buffer.byteLength(JSON.stringify(["setContributions", { json, unit: 99999, unitCount: 99999 }]));

describe("contribution delivery units", () => {
  it("exports the real installed-contributions event from the kernel package", () => {
    expect(exportedPublish).toBe(publishProgramContributionsInstalledV1);
    expect(exportedSubscribe).toBe(subscribeProgramContributionsInstalledV1);
  });
  it("prices the command frame like the fixture and the Rust twin", () => expect(commandWire("") ).toBe(fixture.frameBytes));
  it("keeps the TS and Rust wire cap equal", () => {
    const rust = readFileSync(join(here, "../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/🦀️.rs"), "utf8");
    expect(Number(/CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES: usize = ([\d_]+);/.exec(rust)![1]!.replaceAll("_", ""))).toBe(CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES);
  });
  for (const law of fixture.cases) {
    it(law.name, () => {
      const texts = law.entries.map(entryText);
      const delivery = splitContributionsPack(`[${texts.join(",")}]`, law.cap);
      expect(delivery.units).toEqual(law.units.map((unit) => `[${unit.map((index) => texts[index]).join(",")}]`));
      expect(delivery.refused.map((refusal) => refusal.pluginId)).toEqual(law.refused);
      for (const unit of delivery.units) expect(commandWire(unit)).toBeLessThanOrEqual(law.cap);
      const delivered = delivery.units.flatMap((unit) => JSON.parse(unit) as { pluginId: string }[]).map((entry) => entry.pluginId);
      expect([...delivered, ...delivery.refused.map((refusal) => refusal.pluginId)].sort()).toEqual(law.entries.map((entry) => entry[0]).sort());
    });
  }
  it("refuses an oversize contribution with a localized notice naming the extension", () => {
    const [refusal] = splitContributionsPack(`[${entryText(["giant-ext", "process.machines", "x", 900])}]`, 400).refused;
    expect(refusal).toMatchObject({ pluginId: "giant-ext", topic: "process.machines", capBytes: 400 });
    expect(contributionRefusalNotice(refusal!, "en")).toContain("\"giant-ext\"");
    expect(contributionRefusalNotice(refusal!, "de")).toContain("\"giant-ext\"");
    expect(contributionRefusalNotice(refusal!, "de")).not.toBe(contributionRefusalNotice(refusal!, "en"));
  });
  it("opts an app in through its own unitCount argument", () => {
    expect(appCommandTakesUnitRun({ commands: [{ id: "setContributions", args: [{ id: "json" }, { id: "unitCount" }] }] }, "setContributions")).toBe(true);
    expect(appCommandTakesUnitRun({ commands: [{ id: "setContributions", args: [{ id: "json" }, { id: "pageCount" }] }] }, "setContributions")).toBe(false);
  });
  it("delivers the exact installed receiver and roster, including an empty disable roster", () => {
    const target = new EventTarget();
    const received: ProgramContributionsInstalledV1[] = [];
    const unsubscribe = subscribeProgramContributionsInstalledV1(target, (detail) => received.push(detail));
    const receiver = { pluginId: "cad", appId: "s.cad.cad@1/*#editor", instanceId: 7 };
    const enabled = JSON.stringify([{ pluginId: "cad-extension-spatial-shape", topicContribution: { topic: "cad.computer", payload: { appId: "cad-play", moduleId: "spatial-shape" } } }]);
    publishProgramContributionsInstalledV1(target, { receiver, json: enabled });
    publishProgramContributionsInstalledV1(target, { receiver, json: "[]" });
    unsubscribe();
    publishProgramContributionsInstalledV1(target, { receiver, json: "stale" });
    expect(received).toEqual([{ receiver, json: enabled }, { receiver, json: "[]" }]);
  });
});
