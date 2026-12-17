import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./bim-prepared-emitter.json" with {type:"json"};
import {requirePreparedCompletionEmitterV1} from "../👓️reading/🟦️.ts";

test("a reused BIM completion must use the exact verified emitter", () => {
  const db = new Database(":memory:");
  try {
    const equalPins = db.query(`select ?2 != 'null' and not exists (
      select key, value from json_each(?1)
      except select key, value from json_each(?2)
    ) and not exists (
      select key, value from json_each(?2)
      except select key, value from json_each(?1)
    )`);
    for (const row of fixture.cases) {
      const pin = row.mutate === "pin" ? null : row.mutate === null ? fixture.expected : {...fixture.expected, [row.mutate]: row.value};
      const independent = Boolean(equalPins.values(JSON.stringify(fixture.expected), JSON.stringify(pin))[0]?.[0]);
      expect(independent).toBe(row.accepted);
      const verify = () => requirePreparedCompletionEmitterV1(fixture.expected as Parameters<typeof requirePreparedCompletionEmitterV1>[0], pin);
      if (row.accepted) expect(verify).not.toThrow();
      else expect(verify).toThrow("Prepared browser completion emitter differs");
    }
  } finally { db.close(); }
});
