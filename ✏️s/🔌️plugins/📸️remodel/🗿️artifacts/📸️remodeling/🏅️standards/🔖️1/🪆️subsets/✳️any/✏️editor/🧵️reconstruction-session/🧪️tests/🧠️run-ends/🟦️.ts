import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("a run is refused from the refusal share of its grant and names the memory in use", async () => {
  const law = await Bun.file(new URL("./🧫️fixtures/🔣️.json", import.meta.url)).json();
  const schema = await Bun.file(new URL("./🧬️schema/🔣️.json", import.meta.url)).json();
  expect(new Ajv({ strict: true }).compile(schema)(law)).toBe(true);
  const db = new Database(":memory:");
  try {
    const verdict = db.query("SELECT ?2 >= ?1 * ?3 / 100 AS refused, ?2 >> 20 AS used, ?1 >> 20 AS grant");
    const read = (grantBytes: number, residentBytes: number) => verdict.get(grantBytes, residentBytes, law.ceiling.refusalPercent) as { refused: number; used: number; grant: number };
    for (const row of law.ceiling.cases) {
      const answer = read(row.grantBytes, row.residentBytes);
      expect({ name: row.name, refused: answer.refused === 1, args: answer.refused === 1 ? [answer.used, answer.grant] : [] }).toEqual({ name: row.name, refused: row.refused, args: row.args });
    }
    const replay = read(law.replay.grantBytes, law.replay.residentBytes);
    expect([replay.refused, replay.used, replay.grant]).toEqual([1, ...law.replay.args]);
  } finally {
    db.close();
  }
});
