/** 🎞️ Law: a canvas that draws only on demand still says once that each set of instances was drawn, asks for a bounded number of frames, and then rests. */
// @vitest-environment jsdom
import { act, cleanup, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { captureShownWorld3dV1, createShownWorld3dV1, handWorld3dCameraV1, useShownWorld3dV1, World3dPaintedProbe, World3dPictureContext, world3dShownV1 } from "../../🖼️last-picture/🪞️shown/🟦️.ts";
import { KeptViewDocumentContext } from "../../../💾️kept-view/🟦️.ts";
import { createWorldBatchStatusStore } from "../../🧱️instance-layers/🧩️instance-batches/🟦️.ts";
import scope from "../../🧫️fixtures/🖼️picture-scope.json" with { type: "json" };

const canvas = vi.hoisted(() => ({ pending: false, asked: 0, draw: undefined as undefined | (() => void) }));
vi.mock("../../🎨️mesh-render/🟦️.tsx", () => {
  const invalidate = () => void ((canvas.pending = true), (canvas.asked += 1));
  return { useFrame: (draw: () => void) => void (canvas.draw = draw), useThree: (pick: (state: { invalidate: () => void }) => unknown) => pick({ invalidate }) };
});

/** The demand loop: it draws while somebody asked for a frame. */
const run = (): number => {
  let frames = 0;
  for (; canvas.pending && frames < 100; frames++) {
    canvas.pending = false;
    canvas.draw!();
  }
  return frames;
};

describe("painted probe", () => {
  afterEach(cleanup);

  it("reaches the painted word once per set of instances and then stops asking", () => {
    const painted: object[] = [];
    const first = ["a"], second = ["a", "b"];
    const view = render(<World3dPaintedProbe of={first} onPainted={(of) => painted.push(of)} />);
    expect(run()).toBe(3);
    expect(painted).toEqual([first]);
    view.rerender(<World3dPaintedProbe of={second} onPainted={(of) => painted.push(of)} />);
    expect(run()).toBe(3);
    expect(painted).toEqual([first, second]);
    const asked = canvas.asked;
    canvas.draw!();
    canvas.draw!();
    expect([canvas.asked, painted.length]).toEqual([asked, 2]);
  });

  it("reports drawing and captures only inside the owning picture scope", async () => {
    const [live, opening, detached, foreign] = scope.owners;
    const openingRegistry = createShownWorld3dV1(), detachedRegistry = createShownWorld3dV1();
    const camera = { position: [1, 1, 1], target: [0, 0, 0], zoom: 1, projection: "perspective", fov: 45, explicitProjection: false, projectionFrame: "content" } as const;
    const scene = { cameraJson: "{}", instancesJson: "[]", meshesJson: "[]" };
    const owners = new Map<string, () => void>();
    const capture = async () => new Blob(["frame"], { type: "image/png" });
    const liveAdoption = vi.fn(), previewAdoption = vi.fn(), foreignAdoption = vi.fn();
    const adoptions = new Map([[live, liveAdoption], [foreign, foreignAdoption]]);
    function Window({ owner }: { owner: string }) {
      const hostRef = useRef<HTMLDivElement>(null), drawn = useRef(false);
      const publish = useShownWorld3dV1({
        windowId: scope.window, surfaceId: owner, controllerId: owner, scene, camera, hostRef,
        drawn: () => drawn.current, capture: () => capture, adopt: adoptions.get(owner) ?? previewAdoption,
      });
      owners.set(owner, () => { drawn.current = true; publish.touch(); });
      return <div ref={hostRef} />;
    }
    const shown = (owner: string) => <KeptViewDocumentContext.Provider value={owner}><Window owner={owner} /></KeptViewDocumentContext.Provider>;
    const view = render(<>
      {shown(live!)}
      {shown(foreign!)}
      <World3dPictureContext.Provider value={openingRegistry}>{shown(opening!)}</World3dPictureContext.Provider>
      <World3dPictureContext.Provider value={detachedRegistry}>{shown(detached!)}</World3dPictureContext.Provider>
    </>);
    try {
      const signal = new AbortController().signal;
      const liveRevision = world3dShownV1.revision(), openingRevision = openingRegistry.revision();
      expect(detachedRegistry.all().map(row => [row.documentId, row.drawn])).toEqual([[detached, scope.drawn[0]]]);
      expect(await captureShownWorld3dV1(detachedRegistry, detached!, scope.window, signal)).toBeNull();
      act(() => owners.get(detached!)!());
      expect(detachedRegistry.all()[0]?.drawn).toBe(scope.drawn[1]);
      expect(world3dShownV1.revision()).toBe(liveRevision);
      expect(openingRegistry.revision()).toBe(openingRevision);
      expect(await captureShownWorld3dV1(detachedRegistry, opening!, scope.window, signal)).toBeNull();
      expect((await captureShownWorld3dV1(detachedRegistry, detached!, scope.window, signal))?.type).toBe("image/png");
      handWorld3dCameraV1(live!, scope.window, camera);
      expect(liveAdoption).toHaveBeenCalledOnce();
      expect(foreignAdoption).not.toHaveBeenCalled();
      expect(previewAdoption).not.toHaveBeenCalled();
    } finally {
      view.unmount();
    }
    expect(detachedRegistry.all()).toEqual([]);
  });

  it("notifies only the owning registry when the final batch changes drawn readiness", () => {
    const registry = createShownWorld3dV1(), batches = createWorldBatchStatusStore(), owner = scope.owners[2]!;
    const [prepared, drawing, completed, outlined] = scope.progress;
    const camera = { position: [1, 1, 1], target: [0, 0, 0], zoom: 1, projection: "perspective", fov: 45, explicitProjection: false, projectionFrame: "content" } as const;
    const scene = { cameraJson: "{}", instancesJson: "[]", meshesJson: "[]" };
    const changes: boolean[] = [];
    batches.publish(prepared!);
    function Window() {
      const hostRef = useRef<HTMLDivElement>(null);
      useShownWorld3dV1({
        windowId: scope.window, surfaceId: owner, controllerId: owner, scene, camera, hostRef,
        drawn: batches.drawn,
        subscribeDrawn: batches.subscribeDrawn, adopt: () => {},
      });
      return <div ref={hostRef} />;
    }
    const view = render(<World3dPictureContext.Provider value={registry}><Window /></World3dPictureContext.Provider>);
    const unsubscribe = registry.subscribe(() => changes.push(registry.all()[0]?.drawn === true));
    const liveRevision = world3dShownV1.revision();
    try {
      act(() => { for (const status of [drawing, completed, outlined]) batches.publish(status!); });
      expect(changes).toEqual([true]);
      expect(world3dShownV1.revision()).toBe(liveRevision);
      view.unmount();
      const revision = registry.revision();
      batches.publish(drawing!);
      expect(registry.revision()).toBe(revision);
    } finally { unsubscribe(); }
  });
});
