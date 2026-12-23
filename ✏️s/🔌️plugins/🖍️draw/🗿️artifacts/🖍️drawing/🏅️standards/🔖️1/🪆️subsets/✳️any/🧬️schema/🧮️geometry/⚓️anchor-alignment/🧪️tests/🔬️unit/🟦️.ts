/** 🧪️ Anchor moves against the shared cases; the average is cross-checked with lodash. */
import { describe, expect, test } from "bun:test";
import { meanBy } from "lodash";
import fixture from "../🧫️fixtures/🔣️.json";
import { anchorMoves, type Axes, type Point, type Target } from "../../🟦️";

const anchors = fixture.anchors as unknown as Point[];

describe("anchor alignment", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) expect<unknown>(anchorMoves(anchors, row.axes as Axes, row.target as Target)).toEqual(row.moves);
  });
  test("averaged anchors meet at the mean, a lone anchor stays", () => {
    const moved = anchorMoves(anchors, "both", "average").map((move, at) => [anchors[at]![0] + move[0], anchors[at]![1] + move[1]]);
    for (const point of moved) expect<unknown>(point).toEqual([meanBy(anchors, 0), meanBy(anchors, 1)]);
    expect<unknown>(anchorMoves([[3, 3]], "both", "average")).toEqual([[0, 0]]);
  });
});
