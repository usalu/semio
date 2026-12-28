import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";

const read = (path: string) => Bun.file(new URL(path, import.meta.url)).json();

test("a stuck job is judged by the turn verdict and its sentence exists in both languages, a slow job outlasts the idle limit", async () => {
  const law = await read("../🧫️fixtures/🚱️refused/🔣️.json");
  expect(new Ajv({ strict: true, allowUnionTypes: true }).compile(await read("../🧬️schema/🚱️refused/🔣️.json"))(law)).toBe(true);
  const verdict = await read("../../../../../../../../../🔨️modules/🧵️job/🚧️turn-verdict/🧫️fixtures/🔣️.json");
  const sentences = await read("../../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🚧️turn-refusal/🔣️.json");
  const db = new Database(":memory:");
  try {
    const judge = db.query("SELECT CASE ?1 WHEN 1 THEN 'turn.demand-exceeds-turn' WHEN 0 THEN 'turn.stalled' END AS code, CASE WHEN ?1 = 2 THEN ?2 > ?3 END AS outlasts");
    for (const row of law.rows) {
      const judged = judge.get(row.mode, law.slowUnits, verdict.idleLimit) as { code: string | null; outlasts: number | null };
      expect({ name: row.name, code: judged.code }).toEqual({ name: row.name, code: row.code });
      if (row.code === "turn.stalled") expect(row.leastTurns).toBe(verdict.idleLimit);
      if (row.code === null) expect(judged.outlasts).toBe(1);
      else for (const language of ["en", "de"]) expect(sentences[row.code][language].length).toBeGreaterThan(0);
    }
  } finally {
    db.close();
  }
});
