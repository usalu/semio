import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { Vector2 } from "three";
import fixture from "./🔣️renderer-extractions.json";
import { marqueeReleaseV1, staleSelectionSourceV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖱️marquee/🟦️.ts";
import { createComponentPreviewGroupV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧱️instance-layers/🤝️component-preview-group/🟦️.ts";

test("marquee fixture agrees with Three.js distances and real decision owner", () => {
  const valid = new Ajv().compile({ type: "array", items: { type: "object", required: ["start", "end", "zoom", "mode", "selected", "expect"], properties: { start: { type: "array", minItems: 2, maxItems: 2 }, end: { type: "array", minItems: 2, maxItems: 2 }, zoom: { type: "number" }, mode: { enum: ["replace", "add", "subtract", "intersect"] }, selected: { type: "boolean" }, expect: { enum: ["select", "deselect", "ignore"] } }, additionalProperties: false } });
  expect(valid(fixture.marquee)).toBe(true);
  for (const row of fixture.marquee) {
    const distance = new Vector2(...row.start as [number, number]).distanceTo(new Vector2(...row.end as [number, number])) * row.zoom;
    const expected = distance > 3 ? "select" : row.mode === "replace" && row.selected ? "deselect" : "ignore";
    expect(row.expect).toBe(expected);
    expect(marqueeReleaseV1(row.start, row.end, row.zoom, row.mode as "replace" | "add" | "subtract" | "intersect", row.selected)).toBe(row.expect);
  }
  expect(staleSelectionSourceV1({ detail: "raster-selection-source-changed" })).toBe(true);
  expect(staleSelectionSourceV1({ detail: "other" })).toBe(false);
});

test("group publishes only complete current samples and cancels stale work", () => {
  const events: string[] = []; let current = true;
  const member = (id: string) => ({ *stage(sample: string) { events.push(`stage:${id}`); yield; return sample === fixture.group.sample; }, canPresent: () => true, present: () => events.push(`present:${id}`), dispose: () => events.push(`dispose:${id}`) });
  const group = createComponentPreviewGroupV1([member("a"), member("b")], () => current, () => events.push("published"));
  group.submit(fixture.group.sample);
  expect(group.step(1)).toBe(true); expect(events).toEqual(["stage:a"]);
  while (group.step(1)) {}
  expect(events).toEqual(fixture.group.order);
  group.submit(fixture.group.sample); current = false; expect(group.step(1)).toBe(false);
  expect(group.closed).toBe(true); expect(events.slice(-2)).toEqual(["dispose:a", "dispose:b"]);
});
