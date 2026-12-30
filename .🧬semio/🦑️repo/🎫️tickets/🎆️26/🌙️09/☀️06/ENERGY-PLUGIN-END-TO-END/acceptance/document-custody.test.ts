/** 🧭️ Independently checks the two-tab write and transfer law used by the browser scenario. */
import {Database} from "bun:sqlite";
import {expect, test} from "bun:test";
import library from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧬️schema/🔣️.json";
import contract from "./fixtures/document-custody.json";
import {scenario} from "./scenarios/95a-document-custody.ts";

test("one change of custody preserves the current revision and permits only its holder to commit", () => {
  using database = new Database(":memory:");
  database.run("CREATE TABLE retained (id INTEGER PRIMARY KEY CHECK (id = 1), writer TEXT NOT NULL CHECK (writer IN ('first', 'second')), revision INTEGER NOT NULL, zone TEXT NOT NULL)");
  database.run("INSERT INTO retained VALUES (1, 'first', 0, ?)", [contract.zoneNames[0]!]);
  const record = database.query("SELECT revision, CASE WHEN writer = 'first' THEN 'writer' ELSE 'viewer' END AS first, CASE WHEN writer = 'second' THEN 'writer' ELSE 'viewer' END AS second FROM retained");
  const write = database.query("UPDATE retained SET revision = revision + 1, zone = ?1 WHERE writer = ?2 AND revision = ?3");
  const stages = [record.get()];
  expect(write.run(contract.zoneNames[1]!, "first", 0).changes).toBe(1);
  stages.push(record.get());
  expect(database.run("UPDATE retained SET writer = 'second' WHERE writer = 'first' AND revision = 1").changes).toBe(1);
  stages.push(record.get());
  expect(write.run(contract.zoneNames[0]!, "first", 1).changes).toBe(0);
  expect(write.run(contract.zoneNames[2]!, "second", 1).changes).toBe(1);
  stages.push(record.get());
  expect(stages).toEqual(contract.ownership);
  expect(database.query("SELECT zone FROM retained").get()).toEqual({zone: contract.zoneNames[2]});
});

test("the browser scenario loads and the handover label follows the published bilingual contract", () => {
  expect(scenario.id).toBe("document-custody");
  expect(contract.handover).toEqual(library.definitions.Words.const.takeOver);
  expect(new Set(contract.zoneNames).size).toBe(3);
  for (const name of contract.zoneNames) expect(new RegExp(`^${RegExp.escape(name)}$`, "u").test(name)).toBe(true);
});
