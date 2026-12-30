import { cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { rigAnimatedInstances } from "../../🔲️drawn/🟦️.ts";
import { worldMaterialVariant } from "../../🎨️variants/🟦️.ts";
import { createRigLaneReader } from "../../🧬️lane/🟦️.ts";
import { useRigReading } from "../../📖️reading/🟦️.ts";
import { base64 } from "../🧰️build.ts";
import decodeReuse from "./rig-decode-reuse.json";
import fixture from "./concurrent-rigs.json";

afterEach(cleanup);

function payload(name: string) {
  return JSON.stringify({
    nodes: Array.from({ length: fixture.nodes }, (_, at) => ({ id: at === 0 ? "node-0" : `${name}-${at}`, parent: -1 })),
    clips: [{ id: "animation-0", name, channels: [{
      node: 0, path: "translation", interpolation: "LINEAR",
      times: { f32: base64([0, 1]) }, values: { f32: base64([0, 0, 0, 1, 0, 0]) },
    }] }],
    variants: [{ name, materials: [{ meshId: "mesh-0", material: { materialLabel: name } }] }],
  });
}

function useScene({ json, at }: { json: string; at: number }) {
  const reading = useRigReading(json);
  const records = [{ id: "node-0-0", meshId: "mesh-0", at }, { id: "node-1-0", meshId: "mesh-0", at }];
  const marked = rigAnimatedInstances(records, reading.lane);
  const varied = worldMaterialVariant([{ id: "mesh-0" }], reading.lane, fixture.variant);
  return { reading, marked, varied };
}

it("two viewports share each local rig reading across updates without evicting each other", () => {
  const [left, right] = fixture.documents.map(payload) as [string, string];
  const revised = payload(fixture.revision);
  const tracked = new Set([left, right, revised]);
  const original = JSON.parse;
  const parses = new Map<string, number>();
  const spy = vi.spyOn(JSON, "parse").mockImplementation((json: string, reviver?: Parameters<typeof original>[1]) => {
    if (tracked.has(json)) parses.set(json, (parses.get(json) ?? 0) + 1);
    return original(json, reviver);
  });
  const total = () => [...parses.values()].reduce((sum, count) => sum + count, 0);
  try {
    const first = renderHook(useScene, { initialProps: { json: left, at: 0 } });
    const second = renderHook(useScene, { initialProps: { json: right, at: 0 } });
    const firstReading = first.result.current.reading;
    const secondReading = second.result.current.reading;
    for (let at = 1; at <= fixture.rounds; at++) {
      first.rerender({ json: left, at });
      second.rerender({ json: right, at });
      expect(first.result.current.reading).toBe(firstReading);
      expect(second.result.current.reading).toBe(secondReading);
      expect(first.result.current.marked.map(record => record.animated === true)).toEqual([true, false]);
      expect(first.result.current.varied[0]?.material?.materialLabel).toBe(fixture.documents[0]);
      expect(second.result.current.varied[0]?.material?.materialLabel).toBe(fixture.documents[1]);
    }
    expect(total()).toBe(fixture.steadyParses);
    first.rerender({ json: revised, at: fixture.rounds + 1 });
    second.rerender({ json: right, at: fixture.rounds + 1 });
    expect(first.result.current.reading).not.toBe(firstReading);
    expect(second.result.current.reading).toBe(secondReading);
    expect(first.result.current.varied[0]?.material?.materialLabel).toBe(fixture.revision);
    expect(total()).toBe(fixture.updatedParses);

    first.unmount();
    second.unmount();
    const reopened = renderHook(useScene, { initialProps: { json: right, at: 0 } });
    expect(reopened.result.current.reading).not.toBe(secondReading);
    expect(parses.get(right)).toBe(2);
  } finally { spy.mockRestore(); }
});

it("reuses exact float buffers across same-file edits and retires them with the file", () => {
  const keys = Array.from({ length: decodeReuse.keyframes }, (_, key) => key);
  const scene = (node: number, last: number) => JSON.stringify({
    nodes: [{ id: "node-0", parent: -1, translation: [node, 0, 0] }],
    skins: [{ joints: [0], inverseBind: { f32: base64(decodeReuse.identity) } }],
    clips: [{ id: "animation-0", name: `Clip ${node}`, channels: [{
      node: 0, path: "translation", interpolation: "LINEAR",
      times: { f32: base64(keys) },
      values: { f32: base64(keys.flatMap((_, at) => [at === keys.length - 1 ? last : 0, 0, 0])) },
    }] }],
  });
  const useViewport = ({ json, owner }: { json: string; owner: string }) => useRigReading(json, owner);
  const exposed = (reading: ReturnType<typeof useViewport>) => {
    const channel = reading.lane!.clips[0]!.channels[0]!;
    return [channel.times, channel.values, reading.lane!.skins[0]!.inverseBind];
  };

  const start = { json: scene(0, 1), owner: "file" };
  const viewport = renderHook(useViewport, { initialProps: start });
  const other = renderHook(useViewport, { initialProps: start });
  let before = exposed(viewport.result.current);
  expect(exposed(other.result.current).map((buffer, at) => buffer === before[at])).toEqual([false, false, false]);
  for (const step of decodeReuse.cases) {
    viewport.rerender({ json: scene(step.node, step.sample), owner: step.owner ?? "file" });
    const after = exposed(viewport.result.current);
    expect(after.map((buffer, at) => buffer === before[at]), step.name).toEqual(step.reused);
    expect(after[1]!.at(-3)).toBe(step.sample);
    expect(viewport.result.current.lane!.nodes[0]!.translation[0]).toBe(step.node);
    before = after;
  }
  viewport.rerender({ json: "{", owner: "new-file" });
  expect(viewport.result.current.lane).toBeNull();
  viewport.rerender({ json: scene(8, 3), owner: "new-file" });
  expect(exposed(viewport.result.current).map((buffer, at) => buffer === before[at])).toEqual([false, false, false]);
});

it("bounds sample maps to the preceding lane and caps the retained entries", () => {
  const skins = Array.from({ length: decodeReuse.entryBudget.input }, (_, index) => {
    const matrix = [...decodeReuse.identity];
    matrix[12] = index;
    return { joints: [0], inverseBind: { f32: base64(matrix) } };
  });
  const rig = JSON.stringify({ nodes: [{ parent: -1 }], skins });
  const read = createRigLaneReader();
  const original = read(rig).lane!.skins;
  const repeated = read(rig).lane!.skins;
  const reused = repeated.filter((skin, index) => skin!.inverseBind === original[index]!.inverseBind);
  expect(reused).toHaveLength(decodeReuse.entryBudget.retained);
  read(JSON.stringify({ nodes: [{ parent: -1 }] }));
  const again = read(rig).lane!.skins;
  expect(again.some((skin, index) => skin!.inverseBind === repeated[index]!.inverseBind)).toBe(false);
});
