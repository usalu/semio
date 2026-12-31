import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { worldInstanceAliases, worldInstanceIdSet, worldHoveredInstanceIds } from "../🟦️.ts";

describe("instance aliases", () => {
  const aliases = worldInstanceAliases(fixture.instances);
  for (const row of fixture.cases) it(JSON.stringify(row.input), () => expect([...worldInstanceIdSet(aliases, row.input)]).toEqual(row.output));
  it("retains a direct id shared with an interaction target", () => expect([...worldInstanceIdSet(worldInstanceAliases([{ id: "a" }, { id: "b", interactionId: "a" }]), ["a"])]).toEqual(["a", "b"]));
  it("preserves no authored hover", () => expect(worldHoveredInstanceIds(aliases, null, null)).toBeNull());
  it("resolves an explicit hover roster as the complete group", () => expect(worldHoveredInstanceIds(aliases, ["c"], "part")).toEqual(new Set(["c"])));
});
