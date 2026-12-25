/** 🎯️ The transform handles take the document's point once it answers for the picked ids.
 * @see ../🧫️fixtures/🎯️gumball-target/🔣️.json */
import { describe, expect, it } from "vitest";
import { worldGumballTargetV1 } from "../../🔗️instance-selection/🟦️.ts";
import fixture from "../🧫️fixtures/🎯️gumball-target/🔣️.json" with { type: "json" };

type Point = readonly [number, number, number];

describe("where the transform handles sit", () => {
  for (const row of fixture.cases) {
    it(row.name, () => {
      expect(worldGumballTargetV1({ ids: row.ids, gumballTarget: (row.target ?? undefined) as Point | undefined }, row.picked, (row.local ?? undefined) as Point | undefined)).toEqual(row.expected);
    });
  }
});
