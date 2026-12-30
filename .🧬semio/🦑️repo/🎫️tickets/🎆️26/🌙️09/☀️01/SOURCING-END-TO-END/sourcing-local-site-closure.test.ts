import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { localSiteComponentSelectionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts";
import fixture from "./sourcing-local-site-closure.json";

test("the live Sourcing release plan agrees with the independent contribution join", () => {
  const { declared, owners, selectedPackages } = localSiteComponentSelectionV1(process.cwd(), fixture.variant);
  const sqlite = new Database(":memory:");
  try {
    sqlite.exec("create table declared(id text primary key, contributes text); create table requests(id text primary key, consumes text)");
    sqlite.query("insert into requests values (?, ?)").run(fixture.consumer, fixture.topic);
    const insert = sqlite.query("insert into declared values (?, ?)");
    for (const id of fixture.contributors) insert.run(id, fixture.topic);
    insert.run("unrelated", "unrelated.topic");
    const expected = sqlite.query("select id from requests union select d.id from declared d join requests r on d.contributes = r.consumes order by id").all().map(row => (row as { id: string }).id);
    expect(declared).toEqual(expected);
    expect(owners.map(row => row.pluginId).sort()).toEqual(expected);
    expect(selectedPackages).toHaveLength(expected.length);
  } finally {
    sqlite.close();
  }
});
