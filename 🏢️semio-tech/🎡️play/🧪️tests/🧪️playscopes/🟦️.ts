/** 🔭️ A scoped play browser owner (a pane variant or a group) activates exactly its authored panes' component closure. */
import { describe, expect, it } from "vitest";
import project from "../../📋️project.json";
import fixtures from "./🧫️fixtures/🔣️.json";
import replayFixtures from "./🧫️fixtures/replay.json";
import { playReplayTargets, playRuntimeComponentIds, playRuntimeModuleLayout, playScopeIdentity, playScopeTargets } from "../../🔨️modules/🧩️runtime/🟦️.ts";
import { playE2eServiceV1 } from "../../🔨️modules/🧩️runtime/🧪️e2e/🟦️.ts";

type Target = { dependsOn?: string[]; continuous?: boolean; cache?: boolean; options?: { env?: Record<string, string> } };

describe.each(fixtures)("play scope $scope", fixture => {
  it("selects exactly its panes and their runtime components", () => {
    const targets = playScopeTargets(fixture.scope);
    expect(targets.map(target => target.variant)).toEqual(fixture.variants);
    if ("components" in fixture) expect(playRuntimeComponentIds(targets)).toEqual(fixture.components);
    const layout = playRuntimeModuleLayout(targets);
    expect(layout.pluginModuleDirNames.length + layout.extensionModuleDirNames.length - 2).toBe(playRuntimeComponentIds(targets).length);
  });

  it("owns preparation and an isolated continuous service over its scope", () => {
    const targets = project.targets as Record<string, Target>;
    expect(targets[fixture.test]?.dependsOn).toEqual([fixture.serve]);
    expect(targets[fixture.serve]?.dependsOn).toEqual([fixture.prepare]);
    expect(targets[fixture.serve]?.continuous).toBe(true);
    expect(targets[fixture.prepare]?.dependsOn).toEqual([...fixture.activations, "workspace:deps-browsers"]);
    for (const target of [fixture.test, fixture.prepare, fixture.serve]) {
      expect(targets[target]?.cache).toBe(false);
      expect(targets[target]?.options?.env?.SEMIO_TECH_PLAY_SCOPE).toBe(fixture.scope);
    }
    const dev = "dev" in fixture ? (fixture.dev as string | undefined) : undefined;
    if (dev !== undefined) expect(targets[dev]?.dependsOn).toEqual(fixture.activations);
    const full = playE2eServiceV1("workspace"), scoped = playE2eServiceV1("workspace", fixture.scope);
    expect(scoped.root).not.toBe(full.root);
    expect(scoped.owner).not.toBe(full.owner);
  });
});

describe("play scope list", () => {
  it("serves the union of its names in pane order and files it under a digest identity", () => {
    const [first, second] = [fixtures[0]!, fixtures[1]!], list = `${second.variants[0]},${first.variants[0]}`;
    const union = playScopeTargets(list).map(target => target.variant);
    expect(union).toEqual(playScopeTargets().map(target => target.variant).filter(variant => [first.variants[0], second.variants[0]].includes(variant)));
    expect(playScopeIdentity(list)).toMatch(/^selection-[0-9a-f]{12}$/u);
    expect(playScopeIdentity(first.scope)).toBe(first.scope);
    expect(playE2eServiceV1("workspace", list).owner).toBe(`@semio-tech/semio-tech-play:${playScopeIdentity(list)}-e2e`);
    expect(() => playScopeTargets(`${first.scope},unknown`)).toThrow();
  });
});

describe("play scope", () => {
  it("refuses an unknown scope", () => {
    expect(() => playScopeTargets("unknown")).toThrow();
    expect(() => playE2eServiceV1("workspace", "unknown")).toThrow();
  });
});

describe("private Standards replay", () => {
  it.each(replayFixtures)("projects receipt $components onto its pane selection", ({ components, variants }) => {
    const resolve = () => playReplayTargets("standards", components);
    if (variants) expect(resolve().map(target => target.variant)).toEqual(variants);
    else expect(resolve).toThrow(/does not match the component closure/u);
  });

  it("preserves the full scope for a complete receipt", () => {
    const targets = playScopeTargets("standards");
    expect(playReplayTargets("standards", playRuntimeComponentIds(targets))).toEqual(targets);
  });
});
