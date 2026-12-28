/** 🩺️ Once-only framing, the grid option, texture progress and redraw, the batch wire and the playback numbers. */
import { expect, test } from "bun:test";
import { BoxGeometry, InstancedMesh, MeshBasicMaterial, PerspectiveCamera, Vector3 } from "three";
import { fitCameraFromBounds, world3dAutoFitKey, world3dAutoFitOwed, worldGridShown } from "../../🔭️scene-schema/🟦️.ts";
import { worldAppearanceRedraw, worldTextureProgress } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { worldInstancedOverlay } from "../../🧱️instance-layers/🧩️instance-batches/🕸️overlay/🟦️.ts";
import { rigNumberText, rigTimeText } from "../../🎞️rig/🌐️labels/🟦️.ts";

test("a fit record with kept bounds frames once per document", () => {
  const bounds: [number[], number[]] = [[0, 0, 0], [1, 1, 1]];
  const key = world3dAutoFitKey(7, "eye", bounds);
  expect([world3dAutoFitOwed("", key, false), world3dAutoFitOwed(key, world3dAutoFitKey(7, "eye", bounds), false)]).toEqual([true, false]);
  expect(world3dAutoFitKey(8, "eye", bounds)).not.toBe(key);
});

test("a portrait viewport frames the whole sphere", () => {
  const aspect = 0.45;
  const fitted = fitCameraFromBounds([0, 0, 0], 1, { position: [0, -5, 0], target: [0, 0, 0], zoom: 1, fov: 45, up: [0, 0, 1] } as never, 1, aspect, { width: 360, height: 800 } as never);
  const camera = new PerspectiveCamera(45, aspect, 0.1, 1000);
  camera.up.set(0, 0, 1);
  camera.position.set(...(fitted.position as [number, number, number]));
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld(true);
  for (const side of [-1, 1]) expect(Math.abs(new Vector3(side, 0, 0).project(camera).x)).toBeLessThanOrEqual(1);
});

test("the grid option wins over the detail record", () => {
  expect([worldGridShown({ grid: false }, {}), worldGridShown({ grid: true }, { showLodGrid: false }), worldGridShown(null, { showLodGrid: false }), worldGridShown({}, {})]).toEqual([false, true, false, true]);
});

test("progress counts shared and carried pictures, and each arrival asks for a frame", () => {
  const appearance = { closed: false, leases: [{}, {}], textures: new Map([["a", {}]]), pending: 2, listeners: new Set<() => void>() };
  expect(worldTextureProgress([{ appearance: appearance as never }, { appearance: null }])).toEqual({ done: 1, total: 3 });
  let frames = 0;
  const release = worldAppearanceRedraw(appearance as never, () => (frames += 1));
  for (const listener of appearance.listeners) listener();
  release();
  expect([frames, appearance.listeners.size]).toEqual([2, 0]);
});

test("the batch wire shares the matrices, follows the count and is not picked", () => {
  const batch = new InstancedMesh(new BoxGeometry(), new MeshBasicMaterial(), 8);
  batch.count = 0;
  const wire = worldInstancedOverlay(batch as never, new MeshBasicMaterial({ wireframe: true }) as never) as unknown as InstancedMesh;
  batch.count = 5;
  expect([wire.count, wire.instanceMatrix === batch.instanceMatrix, wire.geometry === batch.geometry]).toEqual([5, true, true]);
  const hits: unknown[] = [];
  wire.raycast(null as never, hits as never);
  expect(hits).toEqual([]);
});

test("playback numbers are written in the reader's language, also without one", () => {
  expect([rigNumberText(1.25, "de"), rigNumberText(1.25, "en-GB"), rigNumberText(2, "", 0), rigTimeText(0.5, 2, "de")]).toEqual(["1,25", "1.25", "2", "0,50 / 2,00 s"]);
});
