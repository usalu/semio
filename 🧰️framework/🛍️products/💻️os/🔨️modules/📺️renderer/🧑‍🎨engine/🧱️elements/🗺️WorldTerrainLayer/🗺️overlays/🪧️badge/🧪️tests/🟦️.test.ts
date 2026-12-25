/** 🎯️ A badge lifted over the ground is picked before the ground three.js finds nearer on the same ray. */
import { expect, test } from "bun:test";
import { DoubleSide, Mesh, MeshBasicMaterial, PerspectiveCamera, PlaneGeometry, Raycaster, Sprite, SpriteMaterial, Vector2 } from "three";
import { raycastOnTop } from "../🎯️raycast.ts";

test("the lower half of a marker is hit before the terrain in front of its anchor", () => {
  const camera = new PerspectiveCamera(45, 1.6, 0.1, 10_000);
  camera.position.set(0, -100, 100);
  camera.lookAt(0, 0, 0);
  camera.updateMatrixWorld();
  const ground = new Mesh(new PlaneGeometry(400, 400), new MeshBasicMaterial({ side: DoubleSide }));
  const marker = new Sprite(new SpriteMaterial({ sizeAttenuation: false }));
  marker.position.set(0, 0, 1);
  marker.scale.set(0.05, 0.05, 1);
  marker.updateMatrixWorld();
  ground.updateMatrixWorld();
  const anchor = marker.position.clone().project(camera);
  const raycaster = new Raycaster();
  raycaster.setFromCamera(new Vector2(anchor.x, anchor.y - 0.04), camera);
  expect(raycaster.intersectObjects([ground, marker])[0]!.object).toBe(ground);
  marker.raycast = raycastOnTop;
  const hits = raycaster.intersectObjects([ground, marker]);
  expect(hits.map((hit) => hit.object)).toEqual([marker, ground]);
  ground.geometry.dispose();
});

test("a label is as wide as its text in the font it is drawn with", async () => {
  let font = "10px sans-serif", width = 0, height = 0;
  const context = new Proxy({} as Record<string, unknown>, {
    get: (_, key) => (key === "measureText" ? (text: string) => ({ width: text.length * Number(/(\d+)px/.exec(font)![1]) / 2 }) : () => {}),
    set: (_, key, value) => { if (key === "font") font = value as string; return true; },
  });
  const canvas = { getContext: () => context, get width() { return width; }, set width(value) { width = value; font = "10px sans-serif"; }, get height() { return height; }, set height(value) { height = value; font = "10px sans-serif"; } };
  const before = globalThis.document;
  Object.assign(globalThis, { document: { createElement: () => canvas } });
  try {
    const { paintTerrainBadge } = await import("../🟦️.tsx");
    const { texture, aspect } = paintTerrainBadge({ kind: "label", text: "Institut de Botanique" });
    expect([width, height, aspect]).toEqual([21 * 22 + 32, 64, (21 * 22 + 32) / 64]);
    texture.dispose();
  } finally {
    Object.assign(globalThis, { document: before });
  }
});
