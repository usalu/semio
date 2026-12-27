import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Vector2 } from "three";
import fixture from "./🔣️block2d-pick.json" with { type: "json" };
import { pickSelectArgs } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎯️local-select/🟦️.ts";

const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🌲️hexagonal-cut-concrete-forest-left/🖼️assets/🌲️hexagonal-cut-concrete-forest/🗣️.dsl.semio", import.meta.url), "utf8");

test("the example's real handles produce the documented board pick", () => {
  const table = /handles \[[^\n]+\] \{([\s\S]*?)\n\}/u.exec(source)?.[1];
  expect(table).toBeDefined();
  const rows = table!.trim().split("\n").map(line => {
    const [id, kind, angle, radius] = line.trim().split(/\s+/u);
    return { id: id!, kind: kind!, angle: Number(angle!.replace(/rad$/u, "")), radius: Number(radius) };
  });
  expect(rows).toHaveLength(fixture.expected.handleCount);
  expect(source).toContain(`x=${fixture.camera.x} y=${fixture.camera.y} zoom=${fixture.camera.zoom}`);
  const point = new Vector2(...fixture.pickWorld as [number, number]);
  const ranked = rows.map(row => ({ id: "handle:" + row.id, distance: Math.max(0, point.distanceTo(new Vector2(row.radius * Math.cos(row.angle), row.radius * Math.sin(row.angle))) - 4) })).sort((a, b) => a.distance - b.distance);
  expect(ranked[0]!.id).toBe(fixture.expected.id);
  expect(ranked[0]!.distance).toBeLessThan(ranked[1]!.distance);
  const layers = [{ id: "block2d-kind", role: "overlay", kind: "circle", x: -20, y: -20, width: 40, height: 40 }, ...rows.map(row => ({ id: "handle:" + row.id, role: "handle", kind: "circle", x: row.radius * Math.cos(row.angle) - 4, y: row.radius * Math.sin(row.angle) - 4, width: 8, height: 8 })), { id: "block2d-interaction", role: "meta", pickSelect: true, pick: { domainId: "handle", granularity: "handle" } }];
  const result = pickSelectArgs(layers, fixture.pickWorld as [number, number], 8 / fixture.camera.zoom, "replace");
  expect(result).toEqual({ domainId: fixture.expected.domainId, targets: JSON.stringify([{ granularity: fixture.expected.granularity, id: fixture.expected.id }]), merge: "replace", method: "pick" });
  expect(fixture.panPixels).toEqual([fixture.camera.x * fixture.camera.zoom, fixture.camera.y * fixture.camera.zoom]);
});
