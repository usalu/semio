import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./compiler-growth-custody.schema.json";
import fixture from "./compiler-growth-custody.json";

test("the proposed custody matrix is closed and independently evaluated", () => {
  const valid = new Ajv({ strict: true }).compile(schema);
  expect(valid(fixture)).toBe(true);
  expect(valid({ ...fixture, extra: true })).toBe(false);
  expect(valid({ ...fixture, cases: [{ ...fixture.cases[0], globalClaims: -1 }] })).toBe(false);
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`SELECT
      (?7 AND ((?5 AND NOT ?10) OR NOT (?1 AND ?2 AND NOT ?6))) AS mustRelease,
      (?1 AND ?2 AND NOT ?6 AND NOT ?10 AND ?3 AND ?5 AND ?4 AND NOT ?7 AND ?12) AS mayTransferWait,
      (?1 AND ?2 AND NOT ?6 AND ?10 AND ?8 AND ?7 AND ?11=1) AS mayCompile,
      (?1 AND ?2 AND NOT ?6 AND ?10 AND ?8 AND ?7 AND ?11=1 AND ?9) AS mayPublish`);
    for (const c of fixture.cases) {
      const args = [c.ownerLive,c.sourceSame,c.attached,c.detachAcknowledged,c.deadlineReached,c.cancelled,c.claimHeld,c.funded,c.compiled,c.admitted].map(Number);
      const result = oracle.get(...args,c.globalClaims,Number(c.attemptSettled)) as Record<string,number>;
      for (const key of ["mustRelease", "mayTransferWait", "mayCompile", "mayPublish"] as const) expect(Boolean(result[key]), c.name + ":" + key).toBe(c[key]);
    }
  } finally { db.close(); }
});
