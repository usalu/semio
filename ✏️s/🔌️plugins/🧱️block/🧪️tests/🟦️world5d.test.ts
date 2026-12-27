import { expect, test } from "bun:test";
import fixture from "./🧫️fixtures/🔣️world5d.json" with { type: "json" };
import { WorldVortexMarkers } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🌪️vortex-markers/🟦️.tsx";
import { world3dMarkerInteractionTarget } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts";

function meshId(url: string): string {
  let hash = 0xcbf29ce484222325n;
  for (const byte of new TextEncoder().encode(url)) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
  return "mesh:" + hash.toString(16).padStart(16, "0");
}

test("the world fixture preserves every representation and deduplicates URLs", () => {
  const valid = fixture.representations.filter((row) => row.url.trim().length > 0);
  expect(valid.map((row) => row.id)).toEqual(fixture.expected.instanceIds);
  expect(new Set(valid.map((row) => row.url)).size).toBe(fixture.expected.meshCount);
  const ids = [...new Set(valid.map((row) => meshId(row.url)))];
  expect(ids[0]).not.toBe(ids[1]);
  for (const [url, id] of Object.entries(fixture.expected.meshIds)) expect(meshId(url)).toBe(id);
  expect(meshId("data:model/gltf-binary;base64," + "A".repeat(4096)).length).toBe(21);
  expect(meshId(valid[0]!.url)).toBe(meshId([...valid].reverse().find((row) => row.id === valid[0]!.id)!.url));
});

test("grip ownership and selection do not depend on representation order", () => {
  const marker = { fullId: fixture.partId + ":" + fixture.grip.id, interactionGranularityId: "grip", interactionId: "grip:" + fixture.grip.id };
  expect(marker.fullId).toBe(fixture.expected.gripFullId);
  expect(world3dMarkerInteractionTarget("vortex", marker.fullId, marker)).toEqual({ granularity: "grip", id: "grip:north" });
});

test("the fixture pose is a quarter-turn with non-uniform scale", () => {
  const [x, y, z, w] = fixture.pose.orientation;
  expect(Math.hypot(x!, y!, z!, w!)).toBeCloseTo(1);
  expect(1 - 2 * (y! * y! + z! * z!)).toBeCloseTo(0);
  expect(2 * (x! * y! + z! * w!)).toBeCloseTo(1);
  expect(fixture.pose.scale).toEqual([2, 3, 4]);
});


test("the read-only fixture disables world interaction", () => {
  const noop = () => {};
  const marker = { fullId: fixture.expected.gripFullId, position: fixture.grip.position as [number, number, number] };
  const props = { vortices: [marker], palette: { neutral: { lineColor: "#888888" } } as never, brushMode: false, onHover: noop, onVortexSelect: noop, onBrushPlace: noop, onVortexPointerArm: noop, onVortexPointerMove: noop, onVortexPointerUp: noop, onConnectDragHover: noop, onConnectDragDrop: noop };
  const hit = (interactive: boolean) => (WorldVortexMarkers({ ...props, interactive }) as any).props.children[0].props.children[0].props;
  expect(hit(fixture.expected.viewerInteractive).onPointerDown).toBeUndefined();
  expect(hit(true).onPointerDown).toBeFunction();
});
