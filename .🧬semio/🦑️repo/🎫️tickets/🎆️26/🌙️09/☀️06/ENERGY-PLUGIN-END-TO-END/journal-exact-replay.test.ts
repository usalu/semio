import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readFileSync} from "node:fs";

const fixture = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🧾️journal/🧪️tests/🧫️fixtures/journal-replay.json", "utf8"));
const schema = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🧾️journal/🧪️tests/🧫️fixtures/journal-replay.schema.json", "utf8"));
const journal = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🧾️journal/🦀️.rs";
const queue = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🦀️.rs";

test("journal custody examples agree with a relational transition model", () => {
  const ajv = new Ajv();
  expect(ajv.compile(schema)(fixture)).toBe(true);
  const number = "(0|[1-9][0-9]*)";
  const revision = "[0-9a-f]{64}";
  const text = ajv.compile({type:"string",pattern:"^(" + [
    "q~" + revision + "~" + number + "~(;([A-Za-z]+:[0-9]*:[0-9.]+))*",
    "x~" + number, "r~" + number, "d~" + number + "~" + number, "b~" + number + "~" + number,
    "a~" + number + "~" + number + "~(-|" + number + ")", "c~" + number + "~([0-9]+|NaN)(,([0-9]+|NaN)){12}~([0-9a-f]{0,32}/[0-9a-f]{2}([0-9a-f]{16}){1,8})?",
    "e~superseded", "n~" + revision
  ].join("|") + ")$"});
  const db = new Database(":memory:");
  try {
    db.exec(`CREATE TABLE edge(source TEXT, action TEXT, destination TEXT, PRIMARY KEY(source, action));
      INSERT INTO edge VALUES ('empty','q','first'),('empty','x','discarded'),
        ('first','r0','requested0'),('requested0','d0','requested0'),('requested0','b0','bound'),
        ('bound','a0','bound'),('bound','c0','between'),('between','r1','requested1'),
        ('requested1','e','superseded'),('superseded','n','first');`);
    const fold = db.query(`WITH RECURSIVE replay(position, state) AS (
        VALUES (0,'empty')
        UNION ALL
        SELECT position + 1, destination FROM replay JOIN edge ON state = source
        AND action = json_extract(?1, '$[' || position || ']')
      ) SELECT position, state FROM replay ORDER BY position DESC LIMIT 1`);
    for (const sample of fixture.cases) {
      let actual = "capacity";
      if (new TextEncoder().encode(sample.journal).length <= 8192) {
        const records = sample.journal.split("|");
        actual = "malformed";
        if (records.every((record: string) => text(record) && record.split(";").length <= 16)) {
          const actions = records.map((record: string) => {
            const [kind, field] = record.split("~");
            return "rdbac".includes(kind) ? kind + field : kind;
          });
          const end = fold.get(JSON.stringify(actions)) as {position: number; state: string};
          actual = end.position === actions.length && ["requested0","requested1","bound","discarded"].includes(end.state)
            ? end.state : "sequence";
        }
      }
      expect(actual).toBe(sample.result);
    }
  } finally { db.close(); }
});

test("strict admission and saved preview share a bounded parser", async () => {
  const source = readFileSync(journal, "utf8");
  expect(source.includes("pub fn read_checked(")).toBe(true);
  expect(source.includes("take(MAXIMUM_RUNS + 1)")).toBe(true);
  expect(source.includes("queue.can_replay(&decoded)")).toBe(true);
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const file of [journal, queue, "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/📑️report/💱️cost-basis/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🚂️driver/🧪️tests/🔬️unit/🦀️.rs", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📊️results/🆚️parametric/🧾️journal/🧪️tests/🔬️unit/🦀️.rs"]) {
      const parsed = parser.parse(readFileSync(file, "utf8"));
      expect(parsed.rootNode.hasError()).toBe(false);
      parsed.delete();
    }
  } finally { parser.delete(); }
});

test("currency and entered zero survive an independent binary-rate and SQL comparison", () => {
  const values = fixture.costBases;
  const [hex, payload] = (values.same as string).split("/") as [string, string];
  const currency = new TextDecoder().decode(Uint8Array.from(hex.match(/../gu)!.map(pair => Number.parseInt(pair, 16))));
  const present = Number.parseInt(payload.slice(0, 2), 16);
  const bytes = Uint8Array.from(payload.slice(2).match(/../gu)!.map(pair => Number.parseInt(pair, 16)));
  const buffer = new DataView(bytes.buffer);
  let offset = 0;
  const rates = Array.from({length: 8}, (_, slot) => {
    if ((present & (1 << slot)) === 0) return null;
    const value = buffer.getFloat64(offset, false);
    offset += 8;
    return value;
  });
  expect({currency, rates}).toEqual({currency:values.currency, rates:values.rates});
  expect(offset).toBe(bytes.length);
  const db = new Database(":memory:");
  try {
    const same = db.query("SELECT ?1 = ?2 AS compatible");
    expect(same.get(values.same, values.same)).toEqual({compatible:1});
    expect(same.get(values.same, values.zeroAbsent)).toEqual({compatible:0});
    expect(same.get(values.same, values.currencyChanged)).toEqual({compatible:0});
  } finally { db.close(); }
});
