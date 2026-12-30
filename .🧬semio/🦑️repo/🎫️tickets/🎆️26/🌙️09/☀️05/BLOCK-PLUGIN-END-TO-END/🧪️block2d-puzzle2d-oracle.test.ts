import { test, expect } from "bun:test";
import { assertPlaced, number } from "./🧪️block2d-puzzle2d-oracle.ts";
import fixture from "./🧪️block2d-puzzle2d-oracle.json";
const { kind, catalog, snapshot } = fixture;
const handle = snapshot.nodes[0].handles[0];
test("presentation and handles match exactly", () => {
 expect(number({ bits: "4052400000000000" })).toBe(73);
 expect(number({ bits: "4044800000000000" })).toBe(41);
 expect(assertPlaced(kind, catalog, snapshot).id).toBe("n");
 for (const bad of [
  { ...snapshot.nodes[0], width: 72 },
  { ...snapshot.nodes[0], handles: [] },
  { ...snapshot.nodes[0], handles: [{ ...handle, radius: 0.75 }] },
  { ...snapshot.nodes[0], handles: [{ ...handle, handleKind: "other" }] },
 ]) expect(() => assertPlaced(kind, catalog, { nodes: [bad] })).toThrow();
});
