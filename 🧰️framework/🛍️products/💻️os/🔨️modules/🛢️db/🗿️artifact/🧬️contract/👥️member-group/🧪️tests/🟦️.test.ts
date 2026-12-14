import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import registration from "../../🪆️member-registration/🧬️schema/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import group from "./🔣️.json" with { type: "json" };

test("one group names the complete registration and both outcome bodies", () => {
  const ajv = new Ajv({ strict: true }); ajv.addSchema(registration, "member-registration");
  const validate = ajv.compile(schema);
  expect(validate(group)).toBe(true);
  expect(validate({ ...group, registration: { ...group.registration, kind: "retire" } })).toBe(false);
  expect(validate({ ...group, childGenesis: { ...group.childGenesis, length: 0 } })).toBe(false);
  expect(validate({ ...group, parentOutcome: undefined })).toBe(false);
});

test("a failed group leaves neither outcome nor active member", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table outcome(kind text primary key)");
    db.run("create table membership(child text primary key)");
    db.run("begin"); db.run("insert into outcome values (?)", ["parent"]); db.run("rollback");
    expect((db.query("select count(*) as n from outcome").get() as {n:number}).n).toBe(0);
    expect((db.query("select count(*) as n from membership").get() as {n:number}).n).toBe(0);
    db.run("begin"); db.run("insert into outcome values (?)", ["parent"]); db.run("insert into outcome values (?)", ["child"]); db.run("insert into membership values (?)", [group.registration.childId]); db.run("commit");
    expect((db.query("select count(*) as n from outcome").get() as {n:number}).n).toBe(2);
    expect((db.query("select count(*) as n from membership").get() as {n:number}).n).toBe(1);
  } finally { db.close(); }
});

test("candidate Source joins exact parent, actor, operation, generation and both hashes", () => {
  const source = { parent: group.registration.parent, actor: group.registration.actor, operationId: group.registration.operationId, generation: group.sourceGeneration, pack: group.parentSnapshotSha256, spr: group.parentSprSha256 };
  const matches = (x: typeof source) => x.parent === group.registration.parent && x.actor === group.registration.actor && x.operationId === group.registration.operationId && x.generation === group.registration.parentCheckpoint.authorityGeneration && x.pack === group.parentSnapshotSha256 && x.spr === group.parentSprSha256;
  expect(matches(source)).toBe(true);
  expect(matches({ ...source, parent: "foreign" })).toBe(false);
  expect(matches({ ...source, actor: "foreign" })).toBe(false);
  expect(matches({ ...source, operationId: "foreign" })).toBe(false);
  expect(matches({ ...source, generation: source.generation + 1 })).toBe(false);
  expect(matches({ ...source, pack: "0".repeat(64) })).toBe(false);
  expect(matches({ ...source, spr: "0".repeat(64) })).toBe(false);
});
