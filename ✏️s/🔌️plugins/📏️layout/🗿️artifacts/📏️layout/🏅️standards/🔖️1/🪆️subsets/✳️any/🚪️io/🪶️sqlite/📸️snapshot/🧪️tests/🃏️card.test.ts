/** 🧪️ Card frames cross the relational projection and an independent SQLite engine unchanged. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import semantic from "../../../../🧪️tests/🧫️fixtures/⚙️semantic/🔣️.json";
import { layoutArtifactFromNativeJson, layoutArtifactNativeJson } from "../../../📝️text/📸️snapshot/🪪️native-json/🟦️.ts";
import { layoutSnapshotFromSqliteDatabase, layoutSnapshotToSqliteDatabase, layoutSqliteSchema } from "../🟦️.ts";

test("card frames round trip through their relational rows", async () => {
  const fixture = semantic.cases.find(row => row.name === "update card content and link")!;
  const source = layoutArtifactFromNativeJson(fixture.after), database = await layoutSnapshotToSqliteDatabase(source);
  const engine = new Database(":memory:", { safeIntegers: true });
  engine.exec(layoutSqliteSchema());
  for (const table of database.tables) {
    for (const row of table.rows) engine.query(`INSERT INTO ${table.name} VALUES (${row.values.map(() => "?").join(",")})`).run(...(row.values as never[]));
    table.rows = engine.query(`SELECT * FROM ${table.name} ORDER BY id`).values().map(values => ({ rowid: values[0] as bigint, values: values as never }));
  }
  expect(engine.query("SELECT card_kind, content, link_id FROM layout_frame_card").values()).toEqual([["audio-player", '{"title":"Intro"}', "link-1"]]);
  expect(layoutArtifactNativeJson(await layoutSnapshotFromSqliteDatabase(database))).toEqual(layoutArtifactNativeJson(source));
});
