import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("the queue driver authorizes actions only on a complete canonical journal", async () => {
  const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🧪️tests/🧫️fixtures/journal-authority.json").json();
  const schema = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🧪️tests/🧫️fixtures/journal-authority.schema.json").json();
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  db.exec(`CREATE TABLE edge(source TEXT, action TEXT, destination TEXT);
    INSERT INTO edge VALUES ('empty','q','waiting'), ('waiting','r0','requested'),
      ('requested','b0','running'), ('running','a0','running'), ('requested','d2','dispatched');`);
  const actions: Record<string, string[]> = {
    "": [], request: ["q", "r0"], damage: ["q", "r0", "garbage"],
    unboundProgress: ["q", "r0", "a0"], header: ["q"], binding: ["q", "r0", "b0"],
    dispatchedTwice: ["q", "r0", "d2"], regressAttempt: ["d1"],
    bind: ["b0"], progress: ["a0"], mismatchedProgress: ["b0", "a1"], invalidOutcome: ["cInf"],
  };
  const error = (records: string[]) => {
    if (records.some(action => !/^(q|[rbad][0-9]+)$/.test(action))) return "Malformed";
    const end = db.query(`WITH RECURSIVE replay(position, state) AS (
        VALUES (0,'empty') UNION ALL
        SELECT position + 1, destination FROM replay JOIN edge
          ON state = source AND action = json_extract(?1, '$[' || position || ']')
      ) SELECT position, state FROM replay ORDER BY position DESC LIMIT 1`).get(JSON.stringify(records)) as {position: number; state: string};
    return end.position === records.length && end.state !== "waiting" ? null : "Sequence";
  };
  for (const row of fixture.cases) {
    const current = actions[row.journal]!;
    const actual = error(current) ?? (row.transition === null ? null : error([...current, ...actions[row.transition]!]));
    expect(actual, row.name).toBe(row.error);
  }
  const driver = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🦀️.rs").text();
  const admission = driver.slice(driver.indexOf("pub fn new"), driver.indexOf("fn observe"));
  expect(admission.match(/journal::read_checked\(/g)).toHaveLength(2);
  expect(admission.includes("journal::read(")).toBe(false);
  expect(admission.includes("journal::fold_checked(")).toBe(true);
  expect(admission.indexOf("journal::read_checked(&next)?")).toBeLessThan(admission.indexOf("self.journal = next"));
});
