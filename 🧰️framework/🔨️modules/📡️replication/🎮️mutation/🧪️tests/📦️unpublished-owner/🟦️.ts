/** 📦️ Oracle of the unpublished-owner application: SQLite transactions apply each committed diff atomically, and a table copy plays the cold scratch projection.
 * @see https://sqlite.org/lang_transaction.html
 * @see ./🥒️.feature */
import { defineTestAdapter, type AdapterContext } from "@semio-tech/framework/test/adapter";
import { Database } from "bun:sqlite";

type Fields = { first: number; second: number };
type Row = { id: string; diff: { first?: number; second?: number; refuse?: boolean }; expected: Fields; refused: boolean };
type Corpus = { base: Fields; cases: Row[] };

const CORPUS = "shared://📦️prepared-fields/🔣️.json";

const corpus = (ctx: AdapterContext): Corpus => JSON.parse(new TextDecoder().decode(ctx.inputBytes(CORPUS))) as Corpus;

function store(base: Fields): Database {
  const database = new Database(":memory:");
  database.run("CREATE TABLE fields(name TEXT PRIMARY KEY, value INTEGER NOT NULL)");
  database.run("CREATE TABLE gate(open INTEGER NOT NULL CHECK(open = 1))");
  database.run("CREATE TABLE refusal(later INTEGER NOT NULL)");
  database.run("CREATE TRIGGER later_field_refuses BEFORE UPDATE ON fields WHEN NEW.name = 'second' AND (SELECT later FROM refusal) = 1 BEGIN SELECT RAISE(ABORT, 'later field refused'); END");
  database.run("INSERT INTO fields VALUES ('first', ?), ('second', ?)", [base.first, base.second]);
  return database;
}

function read(database: Database, table = "fields"): Fields {
  const rows = database.query(`SELECT name, value FROM ${table}`).all() as { name: keyof Fields; value: number }[];
  return Object.fromEntries(rows.map((row) => [row.name, row.value])) as Fields;
}

function apply(database: Database, table: string, row: Row): { refused: boolean; retired: number } {
  const touched = (["first", "second"] as const).filter((name) => row.diff[name] !== undefined);
  database.run("DELETE FROM refusal");
  database.run("INSERT INTO refusal VALUES (?)", [row.diff.refuse === true && row.diff.second !== undefined ? 1 : 0]);
  database.run("BEGIN");
  try {
    for (const name of touched) database.run(`UPDATE ${table} SET value = ? WHERE name = ?`, [row.diff[name]!, name]);
    database.run("INSERT INTO gate VALUES (?)", [row.diff.refuse === true ? 0 : 1]);
    database.run("COMMIT");
    return { refused: false, retired: touched.length };
  } catch {
    database.run("ROLLBACK");
    return { refused: true, retired: touched.length };
  }
}

function checked(row: Row, fields: Fields, refused: boolean): void {
  if (refused !== row.refused || fields.first !== row.expected.first || fields.second !== row.expected.second) throw new Error(`${CORPUS}: SQLite disagrees with the committed outcome of ${row.id}`);
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "owner-apply": {
      oracle: (ctx) => {
        const document = corpus(ctx);
        return {
          projection: document.cases.map((row) => {
            const database = store(document.base);
            try {
              const { refused, retired } = apply(database, "fields", row);
              const fields = read(database);
              checked(row, fields, refused);
              return { id: row.id, refused, first: fields.first, second: fields.second, projectionClones: 0, fieldRetirements: retired };
            } finally {
              database.close();
            }
          }),
        };
      },
    },
    "cold-apply": {
      oracle: (ctx) => {
        const document = corpus(ctx);
        return {
          projection: document.cases.map((row) => {
            const database = store(document.base);
            try {
              database.run("CREATE TABLE scratch AS SELECT name, value FROM fields");
              database.run("CREATE UNIQUE INDEX scratch_name ON scratch(name)");
              database.run("CREATE TRIGGER scratch_refuses BEFORE UPDATE ON scratch WHEN NEW.name = 'second' AND (SELECT later FROM refusal) = 1 BEGIN SELECT RAISE(ABORT, 'later field refused'); END");
              const { refused, retired } = apply(database, "scratch", row);
              const scratch = read(database, "scratch");
              checked(row, scratch, refused);
              const original = read(database);
              if (original.first !== document.base.first || original.second !== document.base.second) throw new Error(`${CORPUS}: SQLite changed the original of ${row.id}`);
              return { id: row.id, refused, original, applied: refused ? null : scratch, projectionClones: 1, projectionRetirements: refused ? 1 : 0, fieldRetirements: retired };
            } finally {
              database.close();
            }
          }),
        };
      },
    },
  },
});
