import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import Ajv from "ajv";
import cases from "./replay-atomic-boundary.cases.json";
import schema from "./replay-atomic-boundary.schema.json";

const base = "🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone";
const wire = await import(resolve(base, "🟦️.ts"));
const { AtomicDocumentAssembly, atomicBackbonePart } = await import(resolve(base, "🧩️atomic-group/🟦️.ts"));

function originalParts(): Uint8Array[] {
  const row = { mutation_id: "m", document_id: "d", actor: "a", dependencies: [], observed: null, target: [], diff: { schema: "s", payload: new Uint8Array(65_537).fill(7) }, inverse: { schema: "s", payload: Uint8Array.of(2) }, timestamp: { actor: 1n, physical_ms: 2n, logical: 3n }, transaction: { id: "tx", tool: "flow#original-media" }, verb: null, line: null, references: undefined };
  const encoded = wire.encodeDocumentBackboneEnvelopeBatchExact([row]);
  const logical = Buffer.concat([Buffer.from([0x80, 0, 0x47, 0, 1, 0x65]), Buffer.from(encoded)]);
  const digest = createHash("sha256").update(logical).digest();
  const parts: Uint8Array[] = [];
  for (let offset = 0, ordinal = 0; offset < logical.length; offset += 65_536, ordinal++) {
    const body = logical.subarray(offset, Math.min(offset + 65_536, logical.length));
    const part = new Uint8Array(42 + body.length);
    part.set([0x80, 0, 0x47, 1]); part.set(digest, 4);
    const view = new DataView(part.buffer); view.setUint32(36, logical.length, true); view.setUint16(40, ordinal, true);
    part.set(body, 42); parts.push(part);
  }
  return parts;
}

test("ordinary batch decoding rejects truncated and trailing original bytes", () => {
  expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
  const row = { mutation_id: "m", document_id: "d", actor: "a", dependencies: [], observed: null, target: [], diff: { schema: "s", payload: Uint8Array.of(1, 2, 3) }, inverse: { schema: "s", payload: Uint8Array.of(4) }, timestamp: { actor: 1n, physical_ms: 2n, logical: 3n }, transaction: null, verb: null, line: null, references: undefined };
  const original: Uint8Array = wire.encodeDocumentBackboneEnvelopeBatchExact([row]);
  const db = new Database(":memory:");
  try {
    const equal = db.query<{ same: number }, [Uint8Array, Uint8Array]>("select ?1 = ?2 same");
    for (const law of cases.ordinary) {
      const candidate = law.change === "empty" ? new Uint8Array() : law.change === "drop-last" ? original.subarray(0, original.length - 1) : law.change === "trailing" ? Uint8Array.from([...original, 0]) : original;
      expect(Boolean(equal.get(original, candidate)!.same), law.id).toBe(law.valid);
      if (law.valid) expect(wire.decodeDocumentBackboneEnvelopeBatchExact(candidate)).toHaveLength(1);
      else expect(() => wire.decodeDocumentBackboneEnvelopeBatchExact(candidate), law.id).toThrow();
    }
  } finally { db.close(); }
});

test("atomic physical boundaries follow the schema and independent SQLite roster oracle", async () => {
  expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
  const parts = originalParts(); expect(parts).toHaveLength(2);
  const scope = { documentId: "d", actor: "a", generation: "fixture" };
  const db = new Database(":memory:");
  try {
    db.exec("create table arrivals(position integer primary key, ordinal integer not null)");
    db.exec("create table binding(document text, actor text, generation text)");
    db.query("insert into binding values (?, ?, ?)").run(scope.documentId, scope.actor, scope.generation);
    const insert = db.query("insert into arrivals(position, ordinal) values (?, ?)");
    const roster = db.query<{ value: string }, []>("select case when count(*) < 2 then 'incomplete' when count(*) = 2 and count(distinct ordinal) = 2 and sum(position = ordinal) = 2 then 'canonical' else 'noncanonical' end value from arrivals");
    const disposition = db.query<{ value: string }, [number]>("select case when ?1 then 'rejected' when count(*) != count(distinct ordinal) then 'rejected' when count(*) < 2 then 'pending' else 'complete' end value from arrivals");
    const equal = db.query<{ same: number }, [Uint8Array, Uint8Array]>("select ?1 = ?2 same");
    const binding = db.query<{ ok: number }, [string, string, string]>("select exists(select 1 from binding where document = ?1 and actor = ?2 and generation = ?3) ok");
    const extent = db.query<{ ok: number }, [Uint8Array, number]>("select length(?1) = ?2 ok");
    for (const row of cases.cases) {
      db.exec("delete from arrivals");
      row.arrival.forEach((ordinal, position) => insert.run(position, ordinal));
      expect(roster.get()!.value, row.id).toBe(row.arrivalRoster);
      const observedScope = { ...scope };
      if (row.fault === "foreign-document") observedScope.documentId = "other";
      if (row.fault === "foreign-actor") observedScope.actor = "other";
      if (row.fault === "foreign-generation") observedScope.generation = "other";
      const last = parts[row.arrival[row.arrival.length - 1]!]!.slice();
      if (row.fault === "foreign-digest") last[4] ^= 1;
      const lastInput = row.fault === "truncated-part" ? last.subarray(0, last.length - 1) : last;
      const modelRefusal = !binding.get(observedScope.documentId, observedScope.actor, observedScope.generation)!.ok
        || !equal.get(lastInput.subarray(4, 36), parts[0]!.subarray(4, 36))!.same
        || !extent.get(lastInput, parts[row.arrival[row.arrival.length - 1]!]!.length)!.ok
        || row.fault === "retire-before" || row.fault === "retire-during-seal";
      expect(disposition.get(Number(modelRefusal))!.value, row.id).toBe(row.outcome);
      const owner = new AtomicDocumentAssembly(scope, wire.decodeAtomicDocumentBackboneBatch);
      let output: Awaited<ReturnType<typeof owner.admit>>;
      let rejected = false;
      try {
        for (const [position, ordinal] of row.arrival.entries()) {
          const part = parts[ordinal]!.slice();
          const current = { ...scope };
          if (position === 1) {
            if (row.fault === "foreign-document") current.documentId = "other";
            if (row.fault === "foreign-actor") current.actor = "other";
            if (row.fault === "foreign-generation") current.generation = "other";
            if (row.fault === "foreign-digest") part[4] ^= 1;
            if (row.fault === "retire-before") owner.retire();
          }
          const input = position === 1 && row.fault === "truncated-part" ? part.subarray(0, part.length - 1) : part;
          const turn = owner.admit(current, input);
          if (position === 1 && row.fault === "retire-during-seal") owner.retire();
          output = await turn;
        }
      } catch { rejected = true; }
      const actual = rejected ? "rejected" : output! ? "complete" : "pending";
      expect(actual, row.id).toBe(row.outcome);
      if (output) {
        expect(output.parts.map(part => atomicBackbonePart(part)!.ordinal), row.id).toEqual([0, 1]);
        for (let index = 0; index < 2; index++) expect(equal.get(output.parts[index]!, parts[index]!)!.same, row.id).toBe(1);
      }
      if (row.id === "duplicate-part" || row.fault.startsWith("foreign-") || row.fault === "truncated-part") {
        const recovered = await owner.admit(scope, parts[1]!);
        expect(recovered?.parts.map(part => atomicBackbonePart(part)!.ordinal), row.id).toEqual([0, 1]);
      }
      owner.retire();
    }
  } finally { db.close(); }
});
