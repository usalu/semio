import { expect, test } from "bun:test";
import Ajv from "ajv";
import { isDeepStrictEqual } from "node:util";
import fixture from "./packed-local-reopen.json" with { type: "json" };
import { localReopenProof } from "./packed-local-reopen-proof.ts";

test("reopen requires a new unique tile and the exact edited snapshot", () => {
  const schema = { type: "object", required: ["tileId", "weight", "cases"], properties: { tileId: { type: "string", minLength: 1 }, weight: { type: "string", minLength: 1 }, cases: { type: "array", items: { type: "object", required: ["before", "edited", "reopened", "valid"], properties: { before: { type: "object", required: ["tiles"] }, edited: { type: "object", required: ["tiles"] }, reopened: { type: "object", required: ["tiles"] }, valid: { type: "boolean" } } } } } };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const count = (value: { tiles: { id: string }[] }) => value.tiles.filter(tile => tile.id === fixture.tileId).length;
    const oracle = count(row.before) === 0 && count(row.edited) === 1 && isDeepStrictEqual(row.edited, row.reopened);
    expect(oracle).toBe(row.valid);
    expect(localReopenProof(row.before, row.edited, row.reopened, fixture.tileId)).toBe(row.valid);
  }
});
