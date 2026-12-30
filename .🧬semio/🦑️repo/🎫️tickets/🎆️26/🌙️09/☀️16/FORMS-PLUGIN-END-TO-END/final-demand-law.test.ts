import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "./final-demand-law.schema.json";
import vectors from "./final-demand-law.cases.json";

test("neutral final demand law agrees with SQLite custody oracle", () => {
  const validate = new Ajv2020({ strict: true }).compile(schema);
  expect(validate(vectors)).toBe(true);
  for (const row of vectors.cases) {
    const db = new Database(":memory:");
    try {
      db.run("CREATE TABLE custody (held INTEGER NOT NULL, verified INTEGER NOT NULL, locked INTEGER NOT NULL, refused INTEGER NOT NULL)");
      db.run("INSERT INTO custody VALUES (0,0,0,0)");
      for (const event of row.events) {
        if (event.op === "reserve") db.run("UPDATE custody SET refused = CASE WHEN held > 0 OR refused = 1 OR locked = 1 THEN 1 ELSE 0 END, held = CASE WHEN held = 0 AND refused = 0 AND locked = 0 THEN ? ELSE 0 END", [event.bytes ?? 0]);
        if (event.op === "verify") db.run("UPDATE custody SET verified = CASE WHEN held > 0 AND refused = 0 AND ? = ? THEN 1 ELSE 0 END, refused = CASE WHEN held > 0 AND refused = 0 AND ? = ? THEN 0 ELSE 1 END, held = CASE WHEN held > 0 AND refused = 0 AND ? = ? THEN held ELSE 0 END", [event.fingerprint ?? "", row.expectedFingerprint, event.fingerprint ?? "", row.expectedFingerprint, event.fingerprint ?? "", row.expectedFingerprint]);
        if (event.op === "lock") db.run("UPDATE custody SET locked = CASE WHEN held > 0 AND verified = 1 AND refused = 0 THEN 1 ELSE 0 END, refused = CASE WHEN held > 0 AND verified = 1 AND refused = 0 THEN 0 ELSE 1 END, held = CASE WHEN held > 0 AND verified = 1 AND refused = 0 THEN held ELSE 0 END");
        if (event.op === "cancel" || event.op === "release") db.run("UPDATE custody SET held = 0, verified = 0, locked = 0");
      }
      const state = db.query("SELECT held, locked, refused FROM custody").get() as { held: number; locked: number; refused: number };
      const outcome = state.refused ? "refused" : state.locked && state.held > 0 ? "locked" : state.held === 0 ? "released" : "pending";
      expect(outcome).toBe(row.expected);
      if (row.expected !== "locked") expect(state.held).toBe(0);
    } finally { db.close(); }
  }
});
