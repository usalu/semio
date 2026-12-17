import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️effect-handoff.json" with { type: "json" };
import schema from "./🧬️schema/🔣️effect-handoff.json" with { type: "json" };
import { settlePluginTurn } from "./🟦️.ts";

const idle = { uiPatches: [], effects: [], status: { tag: "idle" }, nextWake: null };

test("job effects leave settlement before later patch acceptance fails", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  const oracle = db.query("select json_extract(value, '$.tag') as tag from json_each(?) where json_extract(value, '$.tag') not in (select value from json_each(?)) order by cast(key as integer)")
    .all(JSON.stringify(fixture.effects), JSON.stringify(fixture.admittedTags)) as { tag: string }[];
  expect(oracle.map(row => row.tag)).toEqual(fixture.remainingTags);
  db.close();

  const exercise = async (fail: boolean) => {
    const handed: string[][] = [];
    let accepted = 0;
    const activation = { actorId: `handoff-${fail}`, assertActive() {}, turn: async () => ({ ...idle, effects: fixture.effects, deferredEvents: 0 }) };
    const result = settlePluginTurn(activation.actorId, { ...idle, deferredEvents: 1 }, "Interactive", new Set(), () => {
      if (++accepted === 2 && fail) throw new Error("patch acceptance failed");
      return [];
    }, false, activation as never, undefined, undefined, undefined, undefined, effects => {
      const admitted = effects.filter(effect => fixture.admittedTags.includes(effect.tag));
      if (admitted.length) handed.push(admitted.map(effect => effect.tag));
      return effects.filter(effect => !fixture.admittedTags.includes(effect.tag));
    });
    if (fail) await expect(result).rejects.toThrow("patch acceptance failed");
    else expect((await result).effects.map(effect => effect.tag)).toEqual(oracle.map(row => row.tag));
    expect(handed).toEqual([fixture.admittedTags]);
  };
  await exercise(true);
  await exercise(false);
});
