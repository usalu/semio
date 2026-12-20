import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {workerStatusActivationV1} from "../🟦️.ts";
import fixtures from "./🔣️.json" with {type:"json"};

test("activation requires accepted launch and current verified service and grant", () => {
  const oracle = new Database(":memory:");
  try {
    const verdicts = oracle.query(`SELECT CASE
      WHEN NOT json_extract(value, '$.request.accepted') THEN 'staged'
      WHEN json_extract(value, '$.request.verifiedGrantGeneration') = json_extract(value, '$.request.generation')
       AND json_extract(value, '$.request.verifiedServiceGeneration') = json_extract(value, '$.request.generation') THEN 'ready'
      ELSE 'pending' END AS state FROM json_each(?) ORDER BY key`).all(JSON.stringify(fixtures)) as {state: string}[];
    const expected = fixtures.map(fixture => fixture.expected);
    expect(verdicts.map(row => row.state)).toEqual(expected);
    expect(fixtures.map(fixture => workerStatusActivationV1(fixture.request))).toEqual(expected);
  } finally {oracle.close();}
});
