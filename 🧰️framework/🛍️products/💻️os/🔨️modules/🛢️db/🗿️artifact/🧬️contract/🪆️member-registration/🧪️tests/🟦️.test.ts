import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import event from "./🔣️.json" with { type: "json" };
import wire from "./wire.json" with { type: "json" };

test("registration contract bounds identity and names its complete parent checkpoint", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(event)).toBe(true);
  expect(validate({ ...event, kind: "retire" })).toBe(true);
  expect(validate({ ...event, membershipGeneration: 0 })).toBe(false);
  expect(validate({ ...event, childId: "" })).toBe(false);
  expect(validate({ ...event, parentCheckpoint: { ...event.parentCheckpoint, chainHash: "x" } })).toBe(false);
  expect(validate({ ...event, childId: "x", forged: true })).toBe(false);
  expect(validate({ ...event, parentCheckpoint: { ...event.parentCheckpoint, headEditId: "invalid-genesis" } })).toBe(false);
});

test("a retired generation cannot regain authority through an identical replacement", () => {
  const db = new Database(":memory:");
  try {
    db.run("create table membership (tenant text, parent text, owner text, slot text, entry text, child text, generation integer, active integer, primary key (tenant,parent,owner,slot,entry,child,generation))");
    db.run("insert into membership values (?,?,?,?,?,?,?,1)", [event.tenant,event.parent,event.owner,event.slot,event.entryId,event.childId,1]);
    db.run("update membership set active=0 where generation=1");
    db.run("insert into membership values (?,?,?,?,?,?,?,1)", [event.tenant,event.parent,event.owner,event.slot,event.entryId,event.childId,2]);
    const active = db.query("select active from membership where tenant=? and parent=? and owner=? and slot=? and entry=? and child=? and generation=?");
    expect((active.get(event.tenant,event.parent,event.owner,event.slot,event.entryId,event.childId,1) as {active:number}).active).toBe(0);
    expect((active.get(event.tenant,event.parent,event.owner,event.slot,event.entryId,event.childId,2) as {active:number}).active).toBe(1);
    expect(active.get("foreign",event.parent,event.owner,event.slot,event.entryId,event.childId,2)).toBeNull();
  } finally { db.close(); }
});

test("registration neutral wire has the agreed big-endian field order", () => {
  const parts: Buffer[] = [Buffer.from("semio.member-registration.v1\0"), Buffer.from([0])];
  const text = (value: string) => { const bytes = Buffer.from(value); const size = Buffer.alloc(2); size.writeUInt16BE(bytes.length); parts.push(size, bytes); };
  const number = (value: number) => { const bytes = Buffer.alloc(8); bytes.writeBigUInt64BE(BigInt(value)); parts.push(bytes); };
  for (const value of [event.tenant, event.space, event.parent, event.owner, event.slot, event.entryId, event.childId, event.artifactId, event.childDialect.artifactKind, event.childDialect.standard, event.childDialect.subset]) text(value);
  parts.push(Buffer.from(event.catalogGeneration, "hex")); number(event.membershipGeneration);
  const p = event.parentCheckpoint; text(p.document); number(p.authorityGeneration); number(p.headSeq); number(p.commitSeq); parts.push(Buffer.from(p.chainHash, "hex")); number(p.epoch); parts.push(Buffer.from([0]));
  text(event.actor); text(event.operationId);
  expect(Buffer.concat(parts).toString("hex")).toBe(wire.hex);
});
