/** 📏️ Guide session cases; d3-scale independently maps the released screen pixel of an unturned view to document units. */
import { expect, test } from "bun:test";
import { scaleLinear } from "d3-scale";
import fixture from "./🔣️.json";
import { CanvasGuideSessionV1, type CanvasGuideViewV1 } from "../🟦️.ts";

for (const row of fixture.cases) test(row.name, () => {
  const commands: unknown[] = [];
  const session = new CanvasGuideSessionV1((action, args) => commands.push([action, args]), () => {});
  const view = { camera: row.camera, size: fixture.size, insets: fixture.insets, rulers: row.rulers, utility: row.utility } as unknown as CanvasGuideViewV1;
  session.read(row.record as never);
  expect(session.press({ x: row.press[0]!, y: row.press[1]!, alt: false, shift: false }, view)).toBe(row.taken);
  session.move({ x: row.move[0]!, y: row.move[1]!, alt: false, shift: false }, view);
  session.release();
  expect(commands).toEqual(row.commands as never);
  const added = row.commands.find(([action]) => action === "addGuide")?.[1] as { axis: "x" | "y"; value: number } | undefined;
  if (!added) return;
  const at = added.axis === "x" ? 0 : 1, half = fixture.size[at]! / (2 * row.camera.zoom);
  expect(added.value).toBeCloseTo(scaleLinear([0, fixture.size[at]!], [-half, half])(row.move[at]!), 9);
});
