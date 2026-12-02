import { describe, expect, it } from "bun:test";
import fixture from "./🐍️wgpu-journey-contract.json";
import { addGenerationPassed, liveMeshSurfaces, parseWorld3dTraces, publishedExampleEvidence, viewerPublished } from "./🐍️wgpu-journey-contract.mjs";

describe("WGPU journey evidence", () => {
  it("only accepts a live surface with current instances", () => {
    for (const row of fixture.liveScene) expect(liveMeshSurfaces({ [row.trace]: { instances: 1, meshesHead: "[mesh]" } }, row.windows, { [row.trace]: { sceneInstances: row.instances } }).length > 0).toBe(row.expected);
    const history = ['world3d surface=procedural-preview draws=1 instances=1 meshesHead="[mesh]"', 'world3d surface=procedural-preview draws=0 instances=0 meshesHead="[]"'];
    expect(liveMeshSurfaces(parseWorld3dTraces(history, 1), ["procedural-preview"], { "procedural-preview": { sceneInstances: 1 } })).toEqual([]);
  });
  it("requires viewer publication and its window", () => {
    for (const row of fixture.viewer) expect(viewerPublished([`shell session switch ${JSON.stringify({ step: row.step, app: row.app })}`], row.window ? ["procedural-view-preview"] : [])).toBe(row.expected);
  });
  it("requires the authored mesh identity, roles and bounds in the addressed surface", () => {
    const { oracle, surface } = fixture.publication;
    expect(publishedExampleEvidence(oracle, { surfaces: [surface] }, "procedural-preview").ok).toBe(true);
    expect(publishedExampleEvidence(oracle, { surfaces: [{ ...surface, meshes: [{ ...surface.meshes[0], id: "old" }] }] }, "procedural-preview").ok).toBe(false);
    expect(publishedExampleEvidence(oracle, { surfaces: [surface] }, "procedural-view-preview").ok).toBe(false);
    expect(publishedExampleEvidence(oracle, { surfaces: [{ ...surface, bboxMax: [2, 1, 1] }] }, "procedural-preview").ok).toBe(false);
    expect(publishedExampleEvidence(oracle, null, "procedural-preview").ok).toBe(false);
  });
  it("requires delivered targeted add, a new generation and stable geometry", () => {
    for (const row of fixture.add) expect(addGenerationPassed({ delivered: row.delivered, hitUnderPointer: row.hit ? { id: "generation.add-generation" } : null }, ["generation.generation-1"], row.added ? ["generation.generation-1", "generation.generation-2"] : ["generation.generation-1"], row.stable)).toBe(row.expected);
  });
});
