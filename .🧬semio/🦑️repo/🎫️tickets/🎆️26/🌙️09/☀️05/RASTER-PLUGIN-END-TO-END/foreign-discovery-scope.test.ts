import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./foreign-discovery-scope.schema.json";
import fixture from "./foreign-discovery-scope.fixture.json";

const validate = new Ajv2020().compile(schema);
assert(validate(fixture), JSON.stringify(validate.errors));
const db = new Database(":memory:");
try {
  db.exec("CREATE TABLE scope(project_order INTEGER, id TEXT, prefix TEXT)");
  fixture.projects.forEach((project, index) => project.prefixes.forEach(prefix => db.query("INSERT INTO scope VALUES (?, ?, ?)").run(index, project.id, prefix)));
  for (const row of fixture.cases) {
    const actual = fixture.projects.filter(project => project.prefixes.some(prefix => row.file.startsWith(prefix))).map(project => project.id);
    const oracle = db.query("SELECT id FROM scope WHERE substr(?, 1, length(prefix)) = prefix GROUP BY project_order, id ORDER BY project_order").all(row.file).map((value: any) => value.id);
    assert.deepEqual(actual, row.candidates);
    assert.deepEqual(actual, oracle);
  }
  console.log("Foreign scope vectors agree with SQLite and validate with Ajv");
} finally { db.close(); }
