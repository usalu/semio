import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { nativeDirectoryFoldCollisionsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🪞️fold/🟦️.ts";
import cases from "./fold-safe-writer-boundary.json" with { type: "json" };

test("a clean pre-write census does not constrain future target output names", () => {
 const db=new Database(":memory:");
 try {
  for (const row of cases) {
   expect(nativeDirectoryFoldCollisionsV1(row.before),row.id).toEqual([]);
   expect(nativeDirectoryFoldCollisionsV1([...row.before,...row.writes.map(write=>write.name)]),row.id).toEqual(row.plannedGroups);
   for(const [collation,count] of [["BINARY",row.visibleSensitive],["NOCASE",row.visibleFolded]] as const) {
    db.exec(`CREATE TEMP TABLE outputs(name TEXT COLLATE ${collation} PRIMARY KEY, content TEXT)`);
    const emit=db.query("INSERT INTO outputs VALUES (?,?) ON CONFLICT(name) DO UPDATE SET content=excluded.content");
    for(const name of row.before)emit.run(name,"existing");
    for(const write of row.writes)emit.run(write.name,write.content);
    expect(db.query("SELECT COUNT(*) AS names FROM outputs").get(),row.id).toEqual({names:count});
    db.exec("DROP TABLE outputs");
   }
  }
 } finally { db.close(); }
});
