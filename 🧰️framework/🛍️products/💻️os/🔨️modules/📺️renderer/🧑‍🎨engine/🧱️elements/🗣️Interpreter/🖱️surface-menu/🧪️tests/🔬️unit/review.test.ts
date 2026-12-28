import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/review.json";
import { reviewMenuRequestV1 } from "../../review.ts";

test("review menus preserve surface, position, and entry hits", () => {
  for (const row of fixture.cases) {
    const request = reviewMenuRequestV1(row.kind as "graphTimeline" | "diffView" | "eventFeed", "surface", { x: 7, y: 9 }, row.id ?? undefined);
    expect(request).toEqual({ menu: { id: row.kind, args: null }, surface: { surfaceId: "surface", kind: row.kind, hits: row.hits, selection: [] }, point: { x: 7, y: 9 } });
  }
});
