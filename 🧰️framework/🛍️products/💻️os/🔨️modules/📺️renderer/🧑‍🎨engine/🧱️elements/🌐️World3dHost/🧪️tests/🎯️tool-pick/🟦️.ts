// #region 🧲️Header
/** 🎯️ Tool picking (`🧫️fixtures/🎯️tool-pick.json`): which element a click takes while a tool asks for operands, what is
 * outlined for it, and the refusal message. Third-party check: `three`'s orthographic camera re-derives the fixture's screen
 * positions, so the corpus projection is the one a top view renders. */
// #endregion 🧲️Header

import { act, cleanup, renderHook } from "@testing-library/react";
import { OrthographicCamera, Vector3 } from "three";
import { describe, expect, it } from "vitest";
import corpus from "../🧫️fixtures/🎯️tool-pick.json" with { type: "json" };
import { useWorld3dToolPick } from "../../🎯️tool-pick/🪝️use-tool-pick/🟦️.tsx";
import { world3dToolPickMessage, world3dToolPickOutline, world3dToolPickResolve, type World3dToolPickProjection } from "../../🎯️tool-pick/🟦️.ts";
import type { WorldInstanceRecord, WorldMeshRecord } from "../../🔭️scene-schema/🟦️.ts";

const meshes = corpus.meshes as unknown as readonly WorldMeshRecord[];
const scale = corpus.projection.scale;
const project: World3dToolPickProjection = ([x, y, z]) => ({ x: x * scale, y: y * scale, depth: -z });

describe("World3d tool pick", () => {
  for (const entry of corpus.cases) {
    it(entry.name, () => {
      const result = world3dToolPickResolve(entry.instances as unknown as readonly WorldInstanceRecord[], meshes, entry.pointer as [number, number], entry.accept, project);
      expect(result).toMatchObject(entry.expected);
    });
  }

  for (const entry of corpus.outlines) {
    it(entry.name, () => {
      const items = world3dToolPickOutline([entry.instance] as unknown as readonly WorldInstanceRecord[], meshes, entry.instance.id, entry.element as "object", entry.index);
      expect(items.filter(item => item.kind === "segment")).toHaveLength(entry.segments ?? 0);
      expect(items.filter(item => item.kind === "point")).toHaveLength(entry.points ?? 0);
    });
  }

  for (const entry of corpus.messages) {
    it(`says why a ${entry.kind} is refused`, () => {
      expect(world3dToolPickMessage(entry.kind, entry.accept, "en")).toBe(entry.en);
      expect(world3dToolPickMessage(entry.kind, entry.accept, "de-CH")).toBe(entry.de);
      expect(world3dToolPickMessage(entry.kind, entry.accept, "fr")).toBe(`${entry.en} | ${entry.de}`);
    });
  }

  it("projects like a top view camera", () => {
    const camera = new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
    camera.position.set(0, 0, 10);
    camera.lookAt(0, 0, 0);
    camera.updateMatrixWorld();
    const ndc = new Vector3(2, 1, 0).project(camera);
    expect((ndc.x * 8 * scale) / 2).toBeCloseTo(project([2, 1, 0])!.x, 6);
    expect((ndc.y * 8 * scale) / 2).toBeCloseTo(project([2, 1, 0])!.y, 6);
  });
});

describe("World3d tool pick under a finger", () => {
  const camera = new OrthographicCamera(-4, 4, 4, -4, 0.1, 100);
  camera.position.set(0, 0, 10);
  camera.updateMatrixWorld();
  const line = corpus.cases[0]!;
  const at = (x: number, extra: Record<string, unknown> = {}) => ({ button: 0, clientX: x, clientY: 400, pointerType: "touch", type: "pointerup", ...extra });
  const mount = () => {
    const picks: string[] = [];
    const hook = renderHook(() => useWorld3dToolPick({
      request: { accept: line.accept } as Parameters<typeof useWorld3dToolPick>[0]["request"],
      instances: line.instances as unknown as readonly WorldInstanceRecord[],
      meshes,
      cameraRef: { current: camera },
      hostRef: { current: { getBoundingClientRect: () => new DOMRect(0, 0, 800, 800) } as HTMLDivElement },
      dispatch: action => picks.push(action),
      surfaceId: "cad/top",
      locale: "en",
    }));
    return { picks, hook: () => hook.result.current };
  };

  for (const row of [
    { id: "a mouse picks on the press", run: (pick: ReturnType<ReturnType<typeof mount>["hook"]>) => pick.down(at(500, { pointerType: "mouse" })), picks: 1 },
    { id: "a finger picks when it lifts where it landed", run: (pick: ReturnType<ReturnType<typeof mount>["hook"]>) => { pick.down(at(500)); pick.move(at(502)); pick.up(at(502)); }, picks: 1 },
    { id: "a finger that has not lifted yet picks nothing", run: (pick: ReturnType<ReturnType<typeof mount>["hook"]>) => pick.down(at(500)), picks: 0 },
    { id: "a finger that travels orbits or pans and picks nothing", run: (pick: ReturnType<ReturnType<typeof mount>["hook"]>) => { pick.down(at(500)); pick.move(at(560)); pick.up(at(500)); }, picks: 0 },
    { id: "a finger the browser takes back picks nothing", run: (pick: ReturnType<ReturnType<typeof mount>["hook"]>) => { pick.down(at(500)); pick.up(at(500, { type: "pointercancel" })); }, picks: 0 },
    { id: "a long press or a second finger drops the held pick", run: (pick: ReturnType<ReturnType<typeof mount>["hook"]>) => { pick.down(at(500)); pick.cancel(); pick.up(at(500)); }, picks: 0 },
  ]) {
    it(row.id, () => {
      const world = mount();
      act(() => { row.run(world.hook()); });
      expect(world.picks).toHaveLength(row.picks);
      cleanup();
    });
  }
});
