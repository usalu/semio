import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🗃️geometry-cache/🧪️tests/🔬️unit/📦️envelope.json" with { type: "json" };

test("cached envelope lookup neither creates a missing detail nor changes the existing envelope", () => {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE geometry(module TEXT, value_key TEXT, detail TEXT, envelope TEXT, PRIMARY KEY(module,value_key,detail))");
    db.run("INSERT INTO geometry VALUES (?,?,?,?)", [fixture.module, fixture.values, fixture.detail, JSON.stringify(fixture.envelope)]);
    const lookup = (detail: string) => db.query("SELECT envelope FROM geometry WHERE module=? AND value_key=? AND detail=?").get(fixture.module, fixture.values, detail) as {envelope:string} | null;
    expect(JSON.parse(lookup(fixture.detail)!.envelope)).toEqual(fixture.envelope);
    expect(lookup(fixture.missDetail)).toBeNull();
    expect(db.query("SELECT count(*) AS n FROM geometry").get()).toEqual({n:1});
  } finally { db.close(); }
});
