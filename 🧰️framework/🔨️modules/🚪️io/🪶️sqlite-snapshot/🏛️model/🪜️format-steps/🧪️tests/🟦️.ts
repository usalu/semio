import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { NEWER_FORMAT, parseSqliteDatabaseSchema, readSqliteFormatSteps, requireAdditiveSqliteFormat, writeSqliteFormatSteps, type SqliteDatabase, type SqliteValue } from "../../../🟦️.ts";

type Rows = Record<string, (string | number | null)[][]>;
type Case = { name: string; reader: number; layout: number; step: number | null; tables: Rows; refusal: "newer" | "damaged" | null; rows: Rows | null; written: number };
const law = (await Bun.file(new URL("../🧫️fixtures/🔣️.json", import.meta.url)).json()) as { stepTable: string; steps: string[]; reads: Case[]; writes: Case[] };
const cell = (value: string | number | null): SqliteValue => (typeof value === "number" ? BigInt(value) : value);
const database = (row: Case): SqliteDatabase => {
  const tables = parseSqliteDatabaseSchema(law.steps[row.layout - 1]!).tables.filter((table) => row.tables[table.name]).map((table) => ({ ...table, rows: row.tables[table.name]!.map((values) => ({ rowid: BigInt(values[0] as number), values: values.map(cell) })) }));
  if (row.step !== null) tables.push({ name: law.stepTable, sql: `CREATE TABLE ${law.stepTable} (id INTEGER PRIMARY KEY, step INTEGER NOT NULL)`, rows: [{ rowid: 1n, values: [1n, BigInt(row.step)] }] });
  return { tables };
};

test("a later step reads earlier files and an earlier build refuses later ones", () => {
  requireAdditiveSqliteFormat(law.steps[0]!, law.steps[1]!);
  expect(() => requireAdditiveSqliteFormat(law.steps[1]!, law.steps[0]!)).toThrow();
  for (const row of law.reads) {
    let message: string | undefined;
    let read: SqliteDatabase | undefined;
    try { read = readSqliteFormatSteps(database(row), law.steps.slice(0, row.reader), law.stepTable); } catch (error) { message = String((error as Error).message); }
    expect([row.name, message === undefined ? null : message.includes(NEWER_FORMAT) ? "newer" : "damaged"]).toEqual([row.name, row.refusal]);
    if (read && row.rows) expect(Object.fromEntries(read.tables.map((table) => [table.name, table.rows.map((value) => value.values)]))).toEqual(Object.fromEntries(Object.entries(row.rows).map(([name, rows]) => [name, rows.map((values) => values.map(cell))])));
  }
  for (const row of law.writes) {
    const written = writeSqliteFormatSteps(database(row), law.steps, law.stepTable);
    expect([row.name, Number(written.tables.find((table) => table.name === law.stepTable)?.rows[0]!.values[1] ?? 1n)]).toEqual([row.name, row.written]);
  }
});

test("SQLite itself grows the released file into the later schema with the same empty content", () => {
  const db = new Database(":memory:", { safeIntegers: true });
  try {
    db.run(law.steps[0]!.split(";")[0]!);
    db.run(law.steps[0]!.split(";")[1]!);
    db.run("INSERT INTO note VALUES (1,'a')");
    db.run("ALTER TABLE note ADD COLUMN colour TEXT");
    db.run(law.steps[1]!.split(";")[2]!);
    const upgraded = readSqliteFormatSteps(database(law.reads[0]!), law.steps, law.stepTable);
    for (const table of upgraded.tables) expect(db.query(`SELECT * FROM ${table.name} ORDER BY id`).values()).toEqual(table.rows.map((value) => [...value.values]) as never);
  } finally {
    db.close();
  }
});
