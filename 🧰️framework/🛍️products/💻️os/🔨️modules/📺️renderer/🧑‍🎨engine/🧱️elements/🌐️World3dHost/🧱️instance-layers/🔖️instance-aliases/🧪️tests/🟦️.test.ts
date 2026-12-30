import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { worldInstanceAliases, worldInstanceIds, worldHoveredInstanceIds } from "../🟦️.ts";

describe("instance aliases", () => {
  const aliases = worldInstanceAliases(fixture.instances);
  for (const row of fixture.cases) it(JSON.stringify(row.input), () => expect(worldInstanceIds(aliases, row.input)).toEqual(row.output));
  it("retains a direct id shared with an interaction target", () => expect(worldInstanceIds(worldInstanceAliases([{ id: "a" }, { id: "b", interactionId: "a" }]), ["a"])).toEqual(["a", "b"]));
  it("preserves no authored hover", () => expect(worldHoveredInstanceIds(aliases)).toBeNull());
  it("includes the primary hover when additional hovers exist", () => expect(worldHoveredInstanceIds(aliases, ["c"], "part")).toEqual(new Set(["c", "a", "b"])));
});
