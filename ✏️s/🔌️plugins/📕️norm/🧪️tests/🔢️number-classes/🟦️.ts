/** 🔢️ Every norm database takes the shared IEEE 754 class words and refuses any other, checked by an independent SQLite on each class column. */
import { IEEE754_CLASSES } from "@semio-tech/framework/io/sqlite-snapshot/ieee754";
import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import plan from "../🧫️fixtures/🏃️package-runner/🔣️.json" with { type: "json" };

const artifacts = join(import.meta.dir, "../../🗿️artifacts");
const schemas = readdirSync(artifacts).map(name => [name, join(artifacts, name, "🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql")] as const).filter(([, path]) => existsSync(path));
const refused = ["unknown", "", "Finite", "infinity", "nan "];

describe("norm number classes", () => {
  test("every norm has a database schema", () => expect(schemas).toHaveLength(plan.expectedEditors));
  test.each(schemas)("%s", (_name, path) => {
    const db = new Database(":memory:");
    try {
      db.run(readFileSync(path, "utf8"));
      db.run("PRAGMA foreign_keys=OFF");
      let checked = 0;
      for (const { name: table } of db.query("SELECT name FROM sqlite_schema WHERE type='table'").all() as { name: string }[]) {
        const columns = db.query(`PRAGMA table_info("${table}")`).all() as { name: string; type: string }[];
        const classes = columns.map(column => column.name).filter(name => name.endsWith("_ieee754_class"));
        expect(classes.map(name => name.replace(/_class$/, "")), table).toEqual(columns.map(column => column.name).filter(name => name.endsWith("_ieee754_bits")).map(name => name.replace(/_bits$/, "")));
        if (!classes.length) continue;
        db.run("PRAGMA ignore_check_constraints=ON");
        db.query(`INSERT INTO "${table}" VALUES(${columns.map(() => "?").join(",")})`).run(...columns.map(({ name, type }) => (classes.includes(name) ? "finite" : type === "TEXT" ? "x" : 1)));
        db.run("PRAGMA ignore_check_constraints=OFF");
        for (const column of classes) {
          const write = (word: string) => db.query(`UPDATE "${table}" SET "${column}"=?`).run(word).changes;
          for (const word of refused) expect(() => write(word), `${table}.${column} "${word}"`).toThrow(column);
          for (const word of IEEE754_CLASSES) expect(write(word), `${table}.${column} ${word}`).toBe(1);
          checked++;
        }
      }
      expect(checked).toBeGreaterThan(0);
    } finally {
      db.close();
    }
  });
});
