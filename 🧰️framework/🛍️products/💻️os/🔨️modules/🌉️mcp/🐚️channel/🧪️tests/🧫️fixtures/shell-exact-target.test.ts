import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./shell-exact-target.json" with { type: "json" };
import schema from "./shell-exact-target.schema.json" with { type: "json" };

test("exact shell target corpus agrees with SQLite", () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  db.run("CREATE TABLE instances (instance TEXT, plugin TEXT, app TEXT, artifact TEXT)");
  for (const row of fixture.instances) db.run("INSERT INTO instances VALUES (?, ?, ?, ?)", [row.instanceId, row.pluginId, row.appId, row.artifactRef]);
  for (const row of fixture.cases) {
    const matches = db.query("SELECT instance FROM instances WHERE plugin = ? AND app = ? AND artifact = ? AND ? <> '' AND ? <> '' AND ? <> ''").all(row.pluginId, row.appId, row.artifactRef, row.pluginId, row.appId, row.artifactRef) as { instance: string }[];
    const uniqueInstance = matches.length === 1 && (db.query("SELECT count(*) AS count FROM instances WHERE instance = ?").get(matches[0].instance) as { count: number }).count === 1;
    expect(uniqueInstance ? matches[0].instance : null).toBe(row.expected);
  }
  db.close();
});
