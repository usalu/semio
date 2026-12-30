import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { SaxesParser } from "saxes";
import schema from "./svg-paid-observation.schema.json";
import fixture from "./svg-paid-observation.json";
import roots from "./svg-root-law.json";

test("paid observation corpus has a closed schema", () => {
  const validate = new Ajv({ strict: true }).compile(schema);
  expect(validate(fixture)).toBe(true);
  const row = fixture.cases[0];
  expect(validate({ version: 1, cases: [{ ...row, extra: true }] })).toBe(false);
  expect(validate({ version: 1, cases: [{ ...row, turns: [{ ...row.turns[0], work: -1 }] }] })).toBe(false);
});

test("independent XML parser classifies the exact source", () => {
  for (const row of fixture.cases) {
    const source = roots.cases.find(entry => entry.name === row.source)!;
    expect(source).toBeDefined();
    let root: { local: string; uri: string } | null = null, valid = true;
    try {
      const parser = new SaxesParser({ xmlns: true });
      parser.on("opentag", tag => { root ??= { local: tag.local, uri: tag.uri }; });
      parser.write(source.text).close();
    } catch { valid = false; }
    const result = !source.wellFormedXml ? "invalid-xml" : !valid ? "invalid-namespace" : root?.local === "svg" && root?.uri === "http://www.w3.org/2000/svg" ? "svg-root" : "wrong-root";
    expect(result).toBe(row.classification);
  }
});

test("SQLite checks grants, byte custody and terminal publication", () => {
  const db = new Database(":memory:");
  try {
    const check = db.query(`SELECT ?1 >= 0 AND ?2 >= 0 AND ?2 <= ?1 AND ?3 >= 0 AND ?4 >= 0 AND ?4 <= ?5 AND (?1 >= ?6 OR (?2 = 0 AND ?3 = 0)) AS ok`);
    for (const row of fixture.cases) {
      const source = roots.cases.find(entry => entry.name === row.source)!;
      const bytes = Buffer.from(source.utf8Hex, "hex");
      expect(Buffer.from(new TextEncoder().encode(source.text)).equals(bytes)).toBe(true);
      let offset = 0, state = "running";
      const slices: Buffer[] = [];
      for (const turn of row.turns) {
        expect(check.get(turn.grant, turn.work, turn.bytes, offset + turn.bytes, bytes.length, turn.required)).toEqual({ ok: 1 });
        if (state !== "running" || turn.action !== "advance") {
          expect(turn.work).toBe(0);
          expect(turn.bytes).toBe(0);
        }
        if (turn.action === "advance" && state === "running") {
          if (turn.grant < turn.required) expect(turn.status).toBe("insufficient");
          else if (turn.status === "observed") { expect(offset + turn.bytes).toBe(bytes.length); state = "observed"; }
          else expect(turn.status).toBe("progress");
        } else if (turn.action === "cancel" && state !== "published") {
          state = "cancelled";
          expect(turn.status).toBe("cancelled");
        } else if (turn.action === "publish" && state === "observed" && row.classification === "svg-root") {
          state = "published";
          expect(turn.status).toBe("published");
        } else expect(turn.status).toBe(state === "cancelled" ? "cancelled" : "refused");
        slices.push(bytes.subarray(offset, offset + turn.bytes));
        offset += turn.bytes;
        if (turn.status === "published") {
          expect(db.query("SELECT hex(?1)=hex(?2) AS same").get(Buffer.concat(slices), bytes)).toEqual({ same: 1 });
          expect(turn.outputHex).toBe(source.utf8Hex);
        } else expect(turn.outputHex).toBeNull();
      }
      expect(state).toBe(row.finalState);
    }
  } finally { db.close(); }
});
