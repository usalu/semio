import { strict as assert } from "node:assert";
import { writeFileSync } from "node:fs";
import fixture from "./typed-effect-custody.json";
import "./typed-effect-custody-oracle";
const max64 = (1n << 64n) - 1n;
const projected: unknown[] = [];
for (const row of fixture.cases) {
  const owner = row.origin.kind === "independent" ? { tag: "independent" as const } : { tag: "mounted" as const, val: { ...row.origin.token!, operation: BigInt(row.origin.token!.operation), generation: BigInt(row.origin.token!.generation) } };
  const item = { owner, effect: { tag: "dispatch-action" as const, val: { req: BigInt(row.effect.req), params: { action: row.effect.action, args: undefined, delayMs: BigInt(row.effect.delayMs) } } } };
  projected.push(item);
  assert.ok(item.effect.val.req <= max64 && item.effect.val.params.delayMs <= max64, row.name);
  assert.equal(item.effect.val.params.action, "flowEvalTick", row.name);
  if (owner.tag === "mounted") {
    assert.ok(owner.val.operation <= max64 && owner.val.generation <= max64, row.name);
    assert.equal(owner.val.receiver, row.origin.token!.receiver, row.name);
    assert.equal(owner.val.sequence, row.origin.token!.sequence, row.name);
    assert.equal(owner.val.attempt, row.origin.token!.attempt, row.name);
  }
}
assert.equal(fixture.cases.length, 19);
console.log("Projected 19 examples into the proposed WIT slice; execution and type generation are separate checks.");

const literals = projected.map((item) => JSON.stringify(item, (_key, value) => typeof value === "bigint" ? { __bigint__: value.toString() } : value).replace(/\{"__bigint__":"([0-9]+)"\}/g, "$1n"));
writeFileSync(new URL("./🗑️generated/typed-effect-custody-projection.ts", import.meta.url), "import type { OwnedEffect } from \"./typed-effect-custody-types/interfaces/semio-effect-custody-probe-custody\";\n" + literals.map((item) => "(" + item + " satisfies OwnedEffect);").join("\n") + "\n");
