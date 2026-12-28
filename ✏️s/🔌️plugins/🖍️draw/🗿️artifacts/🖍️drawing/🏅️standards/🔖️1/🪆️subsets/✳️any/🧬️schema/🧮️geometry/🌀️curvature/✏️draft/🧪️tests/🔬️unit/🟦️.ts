/** 🧪️ Draft editing against the shared cases; the painted path is compared with the path of the expected points. */
import { describe, expect, test } from "bun:test";
import cases from "../🧫️fixtures/🔣️.json";
import { curvaturePath } from "../../../🟦️";
import { curvatureDraftPath, curvatureDrag, curvaturePress, curvatureRelease, curvatureRemoveLast, type CurvatureDraftState } from "../../🟦️";

type Point = [number, number];
type Event = { press?: number[]; corner?: boolean; drag?: number[]; release?: boolean; remove?: boolean };

describe("curvature draft", () => {
  test("shared cases", () => {
    for (const row of cases) {
      const draft: CurvatureDraftState = { points: [], held: null };
      let closed = false;
      for (const event of row.events as Event[]) {
        if (event.press) curvaturePress(draft, event.press as Point, 4, event.corner!);
        else if (event.drag) curvatureDrag(draft, event.drag as Point, 4);
        else if (event.release) closed = curvatureRelease(draft);
        else curvatureRemoveLast(draft);
      }
      expect<unknown>(draft.points, row.name).toEqual(row.points);
      expect(closed, row.name).toBe(row.closed);
      expect(curvatureDraftPath(draft, null), row.name).toEqual(curvaturePath(draft.points, false));
    }
  });
});
