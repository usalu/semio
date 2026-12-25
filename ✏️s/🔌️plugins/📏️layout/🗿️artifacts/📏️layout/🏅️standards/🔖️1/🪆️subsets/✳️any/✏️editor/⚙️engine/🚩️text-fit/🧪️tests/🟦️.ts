/** 🚩️ The frames the fit corpus calls covered really have no room: the TypeScript wrap twin cuts no slot out of them, and
 * polygon-clipping finds nothing of them left beside their covers. */
import polygonClipping from "polygon-clipping";
import { describe, expect, it } from "vitest";
import corpus from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { wrapSlot, type FlowObstacle } from "../../🎬️scene/🧵️flow/🟦️.ts";

type Box = [number, number, number, number];
const ring = ([x, y, width, height]: Box): [number, number][] => [[x, y], [x + width, y], [x + width, y + height], [x, y + height]];

describe("layout text fit corpus", () => {
  it("reports every last frame its covers leave no room in", () => {
    for (const row of corpus.cases) {
      const covers = row.covers as Box[];
      if (!covers.length) continue;
      const covered = row.frames.filter((frame) => {
        const [x, y, width, height] = frame.bounds as Box;
        const slot = wrapSlot({ x, y, width, height }, corpus.lineHeight, covers.length, (at) => ring(covers[at]!) as unknown as FlowObstacle, { line: 0, x: 0 });
        const left = polygonClipping.difference([ring([x, y, width, height])], ...covers.map((cover) => [ring(cover)]));
        expect(slot === null || slot === undefined, row.name).toBe(left.length === 0);
        return frame.next === null && left.length === 0;
      });
      expect(covered.map((frame) => frame.id), row.name).toEqual(row.overset);
    }
  });
});
