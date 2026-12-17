import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import { Database } from "bun:sqlite";

const directory = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job");
const ajv = new Ajv2020();
const database = new Database(":memory:");
const predicates = {
  ack: ["expected", `case
    when $.worker and (not $.output or $.workerTurn) then 'worker'
    when $.output then 'output'
    else 'authority'
  end`],
  continuation: ["expected", "$.started and $.source = $.nextSource and $.request = $.nextRequest and $.receipt = $.nextReceipt"],
  handoff: ["transfer", "$.sameWorker and $.sameSource and $.funded and not $.cancelled"],
  publication: ["called", "$.operation = 17 and $.session = 'owner' and $.receipt = $.session and $.frontier = 'current' and $.funded"],
  receiver: ["expected", "$.source = $.nextSource and $.operation = $.nextOperation"],
  route: ["accepted", `$.route.toolId = 'projection-capture'
    and $.route.schemaId = 'framework.reserved.projection-capture.v1'
    and $.route.rawBytes = 1 and $.route.decodedItems = 8192
    and $.route.workPerStep = 4096 and $.route.outputBytes = 4194304
    and $.route.lane = 'HostOnly'`],
} as const;

async function read(name: string) {
  return JSON.parse(await readFile(join(directory, `projection-${name}.json`), "utf8"));
}

try {
  let total = 0;
  for (const [name, [expectedField, predicate]] of Object.entries(predicates)) {
    const fixture = await read(name);
    const validate = ajv.compile(await read(`${name}.schema`));
    if (name !== "route") assert.ok(validate(fixture), ajv.errorsText(validate.errors));
    const condition = predicate.replace(/\$\.([.\w]+)/g, "json_extract(value, '$.$1')");
    const rows = database.query(`select json_extract(value, '$.name') as name, (${condition}) as actual from json_each(?)`)
      .all(JSON.stringify(fixture.cases));
    assert.equal(rows.length, fixture.cases.length);
    for (const [index, row] of rows.entries()) {
      const fixtureCase = fixture.cases[index];
      const result = row as { name: string; actual: number | string };
      assert.equal(result.name, fixtureCase.name);
      const expected = fixtureCase[expectedField];
      assert.equal(result.actual, typeof expected === "boolean" ? Number(expected) : expected, result.name);
      if (name === "route") assert.equal(validate(fixtureCase.route), expected, result.name);
      if (name === "handoff") assert.equal(result.actual, Number(fixtureCase.acknowledge), result.name);
      if (name === "publication") assert.equal(result.actual, Number(!fixtureCase.inputRetained), result.name);
    }
    total += rows.length;
  }

  const validateCrossInput = ajv.compile(await read("cross-input.schema"));
  assert.ok(validateCrossInput(await read("cross-input")), ajv.errorsText(validateCrossInput.errors));
  console.log(`7 fixture schemas and ${total} projection cases passed`);
} finally {
  database.close();
}
