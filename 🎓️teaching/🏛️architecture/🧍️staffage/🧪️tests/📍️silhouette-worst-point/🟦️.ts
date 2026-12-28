/** 📍️ Subject of the worst point of a silhouette gate; the oracle (🐍️.py) is shapely.
 *
 * @see ./🥒️.feature — the scenarios
 * @see ../../🧫️fixtures/📍️silhouette-worst-point/🔣️.json — the vectors
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { worstPointOf } from "../../🔨️modules/🗂️catalog/📍️worst-point/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";

type Vectors = { cellM: number; box: { minX: number; minY: number; maxX: number; maxY: number }; cases: { name: string; drawing: [number, number][]; body: [number, number][] }[] };

const ringOf = (points: readonly (readonly [number, number])[]) => points.map(([x, y]) => ({ x, y }));

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "worst-point-of-a-fin-and-a-notch": {
      subject: () => {
        const vectors = fixture<Vectors>("📍️silhouette-worst-point");
        return {
          projection: vectors.cases.map((c) => {
            const point = worstPointOf({ filled: [[ringOf(c.drawing)]], outlines: [], reference: [[ringOf(c.body)]], visible: [], section: false, box: vectors.box, cell: vectors.cellM })!;
            return { name: c.name, xM: Math.round(point.xM * 10) / 10, yM: Math.round(point.yM * 10) / 10, distanceM: Math.round(point.distanceM * 100) / 100, side: point.side };
          }),
        };
      },
    },
  },
});
