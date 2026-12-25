import assert from "node:assert/strict";
import { test } from "bun:test";
import Ajv from "ajv";
import { distributionAssetName, distributionChunkName, DISTRIBUTION_LAYOUT } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };
import layout from "../../📇️layout.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

test("the closed layout satisfies its schema under ajv", () => {
  const validate = new Ajv({ strict: false }).compile({ $ref: "#/$defs/DistributionLayout", $defs: schema.$defs });
  assert.equal(validate(layout), true, JSON.stringify(validate.errors));
});

test("every chunk and asset a one-plugin playground build reports has exactly one owner", () => {
  for (const row of fixture.cases) {
    const name = row.type === "chunk" ? distributionChunkName(DISTRIBUTION_LAYOUT, row.facts as never) : distributionAssetName(DISTRIBUTION_LAYOUT, row.facts as never);
    assert.equal(name, row.output, JSON.stringify(row.facts));
  }
  for (const row of fixture.rejected) assert.throws(() => (row.type === "chunk" ? distributionChunkName(DISTRIBUTION_LAYOUT, row.facts as never) : distributionAssetName(DISTRIBUTION_LAYOUT, row.facts as never)), /Unowned/u);
});
