import {Database} from "bun:sqlite";
import {expect, test} from "bun:test";
import {readdirSync, readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import required from "./scenario-inventory.json" with {type: "json"};

test("the complete browser suite assigns each scenario its own evidence identity", async () => {
  const folder = join(import.meta.dirname, "scenarios");
  const files = readdirSync(folder).filter(file => file.endsWith(".ts")).sort();
  expect(files).toEqual(required.map(({file}) => file));
  expect(required).toHaveLength(60);
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE scenarios (id TEXT PRIMARY KEY NOT NULL, file TEXT NOT NULL)");
    for (const file of files) {
      const {scenario} = await import(pathToFileURL(join(folder, file)).href);
      expect(scenario?.id).toBeTruthy();
      expect(typeof scenario?.run).toBe("function");
      expect(() => db.run("INSERT INTO scenarios VALUES (?, ?)", [scenario.id, file])).not.toThrow();
    }
    for (const {file, id, requiredChecks} of required) {
      const source = readFileSync(join(folder, file), "utf8");
      for (const check of requiredChecks ?? []) expect(source.includes(JSON.stringify(check)), file).toBe(true);
      expect(db.query("SELECT file FROM scenarios WHERE id = ?").get(id)).toEqual({file});
    }
  } finally {db.close();}
});
