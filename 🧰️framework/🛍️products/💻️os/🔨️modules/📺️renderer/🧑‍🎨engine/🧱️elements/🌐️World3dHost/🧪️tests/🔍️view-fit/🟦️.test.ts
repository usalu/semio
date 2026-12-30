/** 🔍️ The fit bounds, checked against three's own matrix transform, and the flight's timing. */
import { expect, test } from "bun:test";
import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import { worldFitBoundsV1, worldViewFitShareV1, worldViewMenuRowsV1, WORLD_VIEW_FIT_MS } from "../../🔍️view-fit/🟦️.ts";
import fixture from "../../🧫️fixtures/🔍️view-fit.json";

for (const { name, ids } of fixture.cases) test(name, () => {
  const box = new Box3();
  for (const instance of fixture.instances) {
    const named = ids === null || ids.includes(instance.id) || ids.includes((instance as { interactionId?: string }).interactionId ?? "");
    if (!named || (instance as { provisional?: boolean }).provisional) continue;
    const matrix = new Matrix4().compose(new Vector3(...instance.position), new Quaternion(...((instance as { rotation?: number[] }).rotation ?? [0, 0, 0, 1])), new Vector3(...((instance as { scale?: number[] }).scale ?? [1, 1, 1])));
    const vertices = fixture.meshes.find((mesh) => mesh.id === (instance as { meshId?: string }).meshId)?.data.positions ?? [0, 0, 0];
    for (let at = 0; at < vertices.length; at += 3) box.expandByPoint(new Vector3(vertices[at], vertices[at + 1], vertices[at + 2]).applyMatrix4(matrix));
  }
  const bounds = worldFitBoundsV1(fixture.instances as never, fixture.meshes as never, ids && new Set(ids));
  if (box.isEmpty()) return expect(bounds).toBeNull();
  const expected = [box.min.toArray(), box.max.toArray()].flat();
  bounds!.flat().forEach((value, at) => expect(value).toBeCloseTo(expected[at]!, 9));
});

test("the flight is brief and skipped under reduced motion", () => {
  expect([worldViewFitShareV1(0, false), worldViewFitShareV1(WORLD_VIEW_FIT_MS / 2, false), worldViewFitShareV1(WORLD_VIEW_FIT_MS * 3, false), worldViewFitShareV1(0, true)]).toEqual([0, 0.5, 1, 1]);
});

test("the menu rows name both fits, disable focusing nothing and run the asked scope", () => {
  for (const [locale, labels] of [["en", ["Fit view", "Focus selection"]], ["de", ["Ansicht einpassen", "Auswahl fokussieren"]]] as const) {
    const asked: string[] = [];
    const rows = worldViewMenuRowsV1(locale, (scope) => asked.push(scope), false) as { readonly label?: unknown; readonly disabled?: boolean; readonly onSelect?: () => void }[];
    expect(JSON.stringify(rows.slice(1).map((row) => row.label))).toContain(labels[0]);
    expect(JSON.stringify(rows.slice(1).map((row) => row.label))).toContain(labels[1]);
    expect(rows.map((row) => row.disabled ?? false)).toEqual([false, false, true]);
    for (const row of rows.slice(1)) row.onSelect!();
    expect(asked).toEqual(["all", "selection"]);
  }
});
