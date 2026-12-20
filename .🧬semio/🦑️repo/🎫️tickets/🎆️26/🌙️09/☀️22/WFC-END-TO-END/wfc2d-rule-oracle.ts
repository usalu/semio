/** 🧩️ Checks authored WFC 2D examples with independent JSON Schema edge predicates. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import glob from "fast-glob";

const require = createRequire(import.meta.url);
const Ajv = require("ajv");
const ajv = new Ajv();
type Document = {
  tiles: { id: string }[];
  slots: { id: string; pinnedTileId?: string }[];
  edges: { fromSlotId: string; toSlotId: string; relation: string }[];
  rules: { allowed: boolean; tileAId: string; tileBId: string; relation?: string }[];
};

const root = resolve(import.meta.dir, "../../../../../../..");
const modules = glob.sync("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/*/🟦️.ts", { cwd: root, absolute: true }).sort();
assert.equal(modules.length, 4);

function witness(document: Document): ReadonlyMap<string, string> | null {
  const tiles = document.tiles.map(tile => tile.id);
  const claims = document.edges.map(edge => {
    const relationRules = document.rules.filter(rule => rule.relation === undefined || rule.relation === edge.relation);
    const relationPairs = (allow: boolean) => relationRules.filter(rule => rule.allowed === allow).flatMap(rule => [
      [rule.tileAId, rule.tileBId],
      [rule.tileBId, rule.tileAId],
    ]);
    const allowed = relationPairs(true);
    const denied = relationPairs(false);
    const admits = ajv.compile(allowed.length ? {
      type: "array",
      minItems: 2,
      maxItems: 2,
      anyOf: allowed.map(pair => ({ const: pair })),
      ...(denied.length ? { not: { anyOf: denied.map(pair => ({ const: pair })) } } : {}),
    } : false);
    return { ...edge, admits };
  });
  const result = new Map<string, string>();
  function assign(index: number): boolean {
    const slot = document.slots[index];
    if (!slot) return true;
    const available = slot.pinnedTileId === undefined ? tiles : tiles.filter(tile => tile === slot.pinnedTileId);
    for (const tile of available) {
      result.set(slot.id, tile);
      const ready = claims.every(edge => {
        const left = result.get(edge.fromSlotId);
        const right = result.get(edge.toSlotId);
        return left === undefined || right === undefined || edge.admits([left, right]);
      });
      if (ready && assign(index + 1)) return true;
    }
    result.delete(slot.id);
    return false;
  }
  return assign(0) ? result : null;
}

for (const file of modules) {
  const { ID, document } = await import(pathToFileURL(file).href) as { ID: string; document(): Document };
  const problem = document();
  const solution = witness(problem);
  assert.equal(solution?.size, problem.slots.length, ID);
  assert.ok(problem.edges.length > 0, ID);
  const tileIds = new Set(problem.tiles.map(tile => tile.id));
  const impossiblePin = structuredClone(problem);
  let unknown = "unlisted";
  while (tileIds.has(unknown)) unknown += "-tile";
  impossiblePin.slots[0]!.pinnedTileId = unknown;
  assert.equal(witness(impossiblePin), null, ID + " rejects an undeclared pinned tile");
  const noRules = { ...problem, rules: [] };
  assert.equal(witness(noRules), null, ID + " rejects an unlisted edge pair");
  const forbidFirstRelation = {
    ...problem,
    rules: [...problem.rules, ...problem.tiles.flatMap(left => problem.tiles.map(right => ({
      tileAId: left.id, tileBId: right.id, relation: problem.edges[0]!.relation, allowed: false,
    })))],
  };
  assert.equal(witness(forbidFirstRelation), null, ID + " honours explicit denial");
  console.log(ID + ": satisfiable with all " + problem.edges.length + " edges admitted");
}
