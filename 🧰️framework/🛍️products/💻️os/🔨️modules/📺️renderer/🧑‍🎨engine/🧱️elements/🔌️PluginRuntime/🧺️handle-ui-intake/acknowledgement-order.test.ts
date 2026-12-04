import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./acknowledgement-order.json" with {type:"json"};
import { collectUiAcknowledgementTurnsV1 } from "./acknowledgement-order.ts";

test("acknowledgement turns are installed in guest issuance order", async () => {
  const database = new Database(":memory:");
  try {
    const oracle = database.query("select json_extract(value,'$.child') as sequence from json_each(?) order by sequence").all(JSON.stringify(fixture.issued));
    expect(oracle.map(row => (row as {sequence:number}).sequence)).toEqual(fixture.supplemental);
    let last = 0;
    const result = await collectUiAcknowledgementTurnsV1(fixture.initial, 8, async turn => {
      if (turn <= last) throw Error("actor-ui-patch.duplicate-sequence");
      last = turn;
      return fixture.issued.filter(row => row.parent === turn).map(row => row.child);
    });
    expect(result).toEqual(fixture.supplemental);
  } finally { database.close(); }
});

test("an acknowledgement chain stays within the turn ceiling", async () => {
  await expect(collectUiAcknowledgementTurnsV1(1, 2, async turn => [turn + 1])).rejects.toThrow("plugin-ui.acknowledgement-turn-limit");
});
