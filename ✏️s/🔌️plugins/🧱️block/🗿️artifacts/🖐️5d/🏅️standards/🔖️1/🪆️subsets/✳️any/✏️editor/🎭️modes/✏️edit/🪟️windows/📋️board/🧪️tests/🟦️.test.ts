import { expect, test } from "bun:test";
import law from "../../../../../../../../../../../../🧪️tests/🧫️fixtures/🔣️plan5d.json" with { type: "json" };
import { pickSelectArgs } from "../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎯️local-select/🟦️.ts";

test("the Canvas host selects a grip and ignores the part projection", () => {
  const [x, y, width, height] = law.gripBounds;
  const bodyWidth = law.presentation.width;
  const layers = [
    { role: "meta", pickSelect: true, pick: law.pick },
    { id: "part", role: "overlay", kind: "circle", x: -bodyWidth / 2, y: -bodyWidth / 2, width: bodyWidth, height: bodyWidth },
    { id: law.interaction.target.id, role: "handle", kind: "circle", x, y, width, height },
  ];
  const [markerX, markerY] = law.interaction.marker;
  const selected = pickSelectArgs(layers, [markerX!, markerY!], 8, "replace");
  expect(selected?.domainId).toBe(law.pick.domainId);
  expect(JSON.parse(selected?.targets ?? "[]")).toEqual([law.interaction.target]);
  const [bodyX, bodyY] = law.interaction.body;
  expect(pickSelectArgs(layers, [bodyX!, bodyY!], 8, "replace")?.targets).toBe("[]");
});

test("the fixture independently calculates the planar grip bounds", () => {
  const { angle, radius } = law.grip;
  const center = [radius * Math.cos(angle), radius * Math.sin(angle)];
  expect([center[0]! - 4, center[1]! - 4, 8, 8]).toEqual(law.gripBounds);
});
