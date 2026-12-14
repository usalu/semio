import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import query from "./🔣️.json" with { type: "json" };

test("post-apply edge query is closed and requires a complete identity", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(query)).toBe(true);
  expect(validate({ ...query, slot: "" })).toBe(false);
  expect(validate({ ...query, childId: "" })).toBe(false);
  expect(validate({ ...query, entryId: "" })).toBe(false);
  expect(validate({ ...query, entryIndex: -1 })).toBe(false);
  expect(validate({ ...query, target: { ...query.target, forged: true } })).toBe(false);
  expect(validate({ ...query, sourceGeneration: -1 })).toBe(false);
});

test("owned post-apply edge is exact in parent value, slot and child identity", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table edge(parent text, snapshot text, spr text, owner text, slot text, entry text, entry_index integer, child text, artifact text, kind text, standard text, subset text, generation integer, operation text)");
    const values = [query.parentArtifactId, query.parentSnapshotSha256, query.parentSprSha256, query.owner, query.slot, query.entryId, query.entryIndex, query.childId, query.target.artifactId, query.target.dialect.artifactKind, query.target.dialect.standard, query.target.dialect.subset, query.sourceGeneration, query.operationId];
    db.run("insert into edge values (?,?,?,?,?,?,?,?,?,?,?,?,?,?)", values);
    const find = db.query("select count(*) as n from edge where parent=? and snapshot=? and spr=? and owner=? and slot=? and entry=? and entry_index=? and child=? and artifact=? and kind=? and standard=? and subset=? and generation=? and operation=?");
    const count = (v: (string | number)[]) => (find.get(...v) as {n:number}).n;
    expect(count(values)).toBe(1);
    for (const index of [0,1,2,3,4,5,6,7,8,9,10,11,12,13]) { const foreign = [...values]; foreign[index] = (index === 6 || index === 12) ? 2 : "foreign"; expect(count(foreign), String(index)).toBe(0); }
  } finally { db.close(); }
});
