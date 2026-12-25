/** 🧊️ The batch layer mounted in a real react-three-fiber root with only the GPU left out: a schema sized document fills over frames, three.js picks the slot the layer names, and hover repaints. */
import { act, createRoot, extend } from "@react-three/fiber";
import { createElement } from "react";
import * as three from "three";
import { describe, expect, it, vi } from "vitest";
import { type MeshStylePalette } from "../../🧱️elements/🌐️World3dHost/🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { worldSurfaceTintV1 } from "../../🧱️elements/🌐️World3dHost/🎨️mesh-render/🪟️surface-look/🟦️.ts";
import { buildMeshVisuals } from "../../🧱️elements/🌐️World3dHost/🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { WorldInstanceBatchLayer } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🧩️instance-batch-layer/🟦️.tsx";
import { partitionWorldInstances, type WorldBatchStatus } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🧩️instance-batches/🟦️.ts";
import { createWorldInstanceChromeStore } from "../../🧱️elements/🌐️World3dHost/🧱️instance-layers/🪟️instance-chrome-store/🟦️.ts";

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
extend(three as never);

const BOX = {
  normals: [] as number[],
  positions: [-0.5, -0.5, -0.5, 0.5, -0.5, -0.5, 0.5, 0.5, -0.5, -0.5, 0.5, -0.5, -0.5, -0.5, 0.5, 0.5, -0.5, 0.5, 0.5, 0.5, 0.5, -0.5, 0.5, 0.5],
  indices: [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7],
};

const PALETTE = Object.fromEntries(Object.entries({ disabled: "#444444", provisional: "#555555", celebrated: "#666666", selected: "#ff0000", highlighted: "#00ff00", hovered: "#0000ff", neutral: "#cccccc" }).map(([kind, meshColor]) => [kind, { meshColor, lineColor: "#111111", emissiveIntensity: 0, opacity: 1 }])) as unknown as MeshStylePalette;
const chromeOf = (...selected: string[]) => ({ selectedIds: new Set(selected), previewInstanceIds: null, hoveredId: null, hoveredIds: null, hoveredKindId: null });

describe("🧊️ world-3d instance batch layer", () => {
  it("draws 65,536 slots in bounded instanced draws over several frames", async () => {
    const instances = Array.from({ length: 65_536 }, (_unused, index) => ({ id: `slot:${index}`, meshId: "box", position: [(index % 256) * 2, Math.floor(index / 256) * 2, 0] as const }));
    const { batches } = partitionWorldInstances(instances, () => false);
    const chrome = createWorldInstanceChromeStore();
    const select = vi.fn();
    const statuses: (WorldBatchStatus | null)[] = [];
    const canvas = { style: {}, width: 1, height: 1, addEventListener() {}, removeEventListener() {} } as unknown as HTMLCanvasElement;
    const gl = { render() {}, setSize() {}, setPixelRatio() {}, domElement: canvas, shadowMap: {}, xr: { addEventListener() {}, removeEventListener() {} } };
    const root = createRoot(canvas);
    await root.configure({ gl: gl as never, frameloop: "never", size: { width: 800, height: 600, top: 0, left: 0 } });
    let store!: ReturnType<typeof root.render>;
    await act(async () => {
      store = root.render(
        createElement(WorldInstanceBatchLayer, {
          batches,
          instances,
          meshVisuals: new Map([["box", buildMeshVisuals({ id: "box", data: BOX })]]),
          meshDataById: new Map([["box", BOX]]),
          palette: PALETTE,
          chrome,
          targets: { mesh: true, face: false, edge: false, vertex: false } as never,
          pickEnabled: true,
          showEdges: true,
          onStatus: (status) => statuses.push(status),
          onInstancePointerDown: select,
          onInstancePointerMove: () => {},
          onWorldPick: () => {},
          onComponentHover: () => {},
          mergeMode: () => "replace",
        }),
      );
    });
    let frames = 0;
    let time = 0;
    const clock = vi.spyOn(performance, "now").mockImplementation(() => (time += 2));
    let largestStep = 0;
    while (statuses.at(-1)!.drawn < instances.length && frames < 10_000) {
      const before = statuses.at(-1)!.drawn;
      await act(async () => store.getState().advance((frames += 1) * 16));
      largestStep = Math.max(largestStep, statuses.at(-1)!.drawn - before);
    }
    clock.mockRestore();
    expect(statuses.at(-1)).toEqual({ drawn: 65_536, total: 65_536, outlined: 65_536, outlinable: 65_536 });
    expect(largestStep).toBeLessThanOrEqual(1024);
    expect(frames).toBeGreaterThanOrEqual(64);

    const scene = store.getState().scene;
    const meshes: three.InstancedMesh[] = [];
    scene.traverse((object) => {
      if ((object as three.InstancedMesh).isInstancedMesh) meshes.push(object as three.InstancedMesh);
    });
    expect(meshes).toHaveLength(16);
    expect(meshes.reduce((sum, mesh) => sum + mesh.count, 0)).toBe(65_536);

    const target = 40_000;
    const [x, y] = instances[target]!.position;
    const raycaster = new three.Raycaster(new three.Vector3(x + 0.1, y + 0.1, 10), new three.Vector3(0, 0, -1));
    scene.updateMatrixWorld(true);
    const hit = raycaster.intersectObjects(meshes, false)[0]!;
    const picked = hit.object as three.InstancedMesh & { __r3f: { handlers: { onClick: (event: unknown) => void } } };
    await act(async () => picked.__r3f.handlers.onClick({ instanceId: hit.instanceId, faceIndex: hit.faceIndex, shiftKey: false, ctrlKey: false, metaKey: false, stopPropagation() {} }));
    expect(select).toHaveBeenCalledWith(`slot:${target}`, target, expect.anything());

    const tints = (picked.geometry.getAttribute("world3dTint").array as Float32Array);
    const read = () => Array.from(tints.slice(hit.instanceId! * 4, hit.instanceId! * 4 + 4));
    const tintOf = (kind: "neutral" | "selected") => Array.from(Float32Array.from(worldSurfaceTintV1(kind, PALETTE, false)));
    expect(read()).toEqual(tintOf("neutral"));
    await act(async () => chrome.setSnapshot(chromeOf(`slot:${target}`)));
    expect(read()).toEqual(tintOf("selected"));
    await act(async () => chrome.setSnapshot(chromeOf()));
    expect(read()).toEqual(tintOf("neutral"));
    await act(async () => root.unmount());
  }, 120_000);
});
