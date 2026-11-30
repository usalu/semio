import { describe, expect, test } from "bun:test";
import { pointInMarqueeRegion } from "../../🎯️marquee-and-bridges/🟦️.tsx";

const square = [{ x: 10, y: 10 }, { x: 90, y: 10 }, { x: 90, y: 90 }, { x: 10, y: 90 }, { x: 10, y: 14 }];
const corner = [{ x: 1, y: 2 }, { x: 5, y: 2 }, { x: 5, y: 6 }, { x: 1, y: 6 }, { x: 1, y: 3 }];
const kinds = { kvh: { x: 50, y: 40 }, ipe: { x: 30, y: 70 }, casement: { x: 80, y: 20 } };
const enclosed = (polygon: readonly { x: number; y: number }[]) => Object.entries(kinds).filter(([, point]) => pointInMarqueeRegion(point.x, point.y, "lasso", polygon)).map(([id]) => id);

describe("lasso containment", () => {
  test("a freehand polygon selects exactly the points it encloses", () => {
    expect(enclosed(square)).toEqual(["kvh", "ipe", "casement"]);
    expect(enclosed([{ x: 40, y: 30 }, { x: 60, y: 30 }, { x: 60, y: 50 }, { x: 40, y: 50 }])).toEqual(["kvh"]);
  });

  test("a polygon that encloses no point selects nothing", () => {
    expect(enclosed(corner)).toEqual([]);
  });

  test("a concave polygon excludes the points in its notch", () => {
    const notch = [{ x: 0, y: 0 }, { x: 100, y: 0 }, { x: 100, y: 100 }, { x: 60, y: 100 }, { x: 60, y: 30 }, { x: 40, y: 30 }, { x: 40, y: 100 }, { x: 0, y: 100 }];
    expect(enclosed(notch)).toEqual(["ipe", "casement"]);
  });

  test("the rectangle method spans the first and last point and ignores the path between", () => {
    expect(pointInMarqueeRegion(50, 40, "rectangle", [{ x: 10, y: 10 }, { x: 500, y: 0 }, { x: 90, y: 90 }])).toBe(true);
    expect(pointInMarqueeRegion(95, 40, "rectangle", [{ x: 10, y: 10 }, { x: 90, y: 90 }])).toBe(false);
  });
});
