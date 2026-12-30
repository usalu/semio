import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import Ajv from "ajv";
import cases from "./replay-evidence.cases.json";
import schema from "./replay-evidence.schema.json";

const base = "🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone";
const wire = await import(resolve(base, "🟦️.ts"));
const { AtomicDocumentAssembly } = await import(resolve(base, "🧩️atomic-group/🟦️.ts"));

const envelope = () => ({ mutation_id: "m", document_id: "d", actor: "a", dependencies: ["p"], observed: null as string | null, target: [] as string[], diff: { schema: "s", payload: Uint8Array.of(1) }, inverse: { schema: "s", payload: Uint8Array.of(2) }, timestamp: { actor: 1n, physical_ms: 2n, logical: 3n }, transaction: null as {id:string;tool:string} | null, verb: null as string | null, line: null as string | null, references: undefined as string | undefined });
const bytes = (row: ReturnType<typeof envelope>) => wire.encodeDocumentBackboneEnvelopeBatchExact([row]) as Uint8Array;
const hotFrame = (body: Uint8Array): Uint8Array => { const length: number[] = []; for (let n = body.length;; n = Math.floor(n / 128)) { length.push((n % 128) | (n >= 128 ? 128 : 0)); if (n < 128) break; } return Uint8Array.from([1, 1, 0, 1, 0, 8, ...length, ...body]); };
const variant = (change: string) => {
 const row = envelope();
 switch (change) {
  case "none": break;
  case "actor": row.actor = "b"; break;
  case "dependencies": row.dependencies = ["q"]; break;
  case "target": row.target = ["child"]; break;
  case "inverse": row.inverse.payload = Uint8Array.of(3); break;
  case "observed": row.observed = "o"; break;
  case "references": row.references = "0000000000000000000000000000000000000000000000000000000000000000:5b"; break;
  case "timestamp": row.timestamp.logical = 4n; break;
  case "transaction": row.transaction = { id: "tx", tool: "flow#edit" }; break;
  case "verb": row.verb = "edit"; break;
  case "line": row.line = "line"; break;
  default: throw Error(`unknown variant: ${change}`);
 }
 return row;
};
const db = new Database(":memory:");
const matches = db.query<{same:number}, [Uint8Array, Uint8Array]>("select ?1 = ?2 as same");
db.exec("create table bindings (witness text not null, source text not null, primary key (witness, source))");
db.query("insert into bindings values (?, ?)").run("current", "archive-source-1");
const bound = db.query<{ok:number}, [string, string]>("select exists(select 1 from bindings where witness = ?1 and source = ?2) as ok");

test("ordinary original-byte fixture and independent SQLite equality", () => {
 expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
 const original = hotFrame(bytes(envelope()));
 for (const row of cases.cases.filter(row => row.kind === "ordinary")) {
  const payload = bytes(variant(row.change));
  const candidate = hotFrame(payload);
  const decoded = wire.decodeDocumentBackboneEnvelopeBatchExact(payload);
  expect(decoded).toHaveLength(1);
  expect(hotFrame(bytes(decoded[0]!))).toEqual(candidate);
  const incomingSource = row.inputAuthority === "same" ? "archive-source-1" : "incoming-source-2";
  expect(incomingSource === "archive-source-1").toBe(row.inputAuthority === "same");
  const source = row.binding === "bound" ? "archive-source-1" : "foreign-source-3";
  const authority = bound.get(row.witness, source)!.ok === 1;
  const same = matches.get(original, candidate)!.same === 1;
  const result = row.evidence === "missing" || !authority ? "unavailable" : same ? "match" : "mismatch";
  expect(result, row.id).toBe(row.expected);
 }
});

test("complete atomic group retains exact ordered physical parts", async () => {
 const row = envelope(); row.dependencies = []; row.diff.payload = new Uint8Array(65_537).fill(7); row.transaction = { id: "tx", tool: "flow#original-media" };
 const encoded = bytes(row), logical = Buffer.concat([Buffer.from([0x80, 0, 0x47, 0, 1, 0x65]), Buffer.from(encoded)]), digest = createHash("sha256").update(logical).digest();
 const parts: Uint8Array[] = [];
 for (let offset = 0, ordinal = 0; offset < logical.length; offset += 65_536, ordinal++) {
  const chunk = logical.subarray(offset, Math.min(offset + 65_536, logical.length)), part = new Uint8Array(42 + chunk.length);
  part.set([0x80, 0, 0x47, 1]); part.set(digest, 4); const view = new DataView(part.buffer); view.setUint32(36, logical.length, true); view.setUint16(40, ordinal, true); part.set(chunk, 42); parts.push(part);
 }
 expect(parts).toHaveLength(2);
 const scope = { documentId: "d", actor: "a", generation: "fixture" };
 const assembly = new AtomicDocumentAssembly(scope, wire.decodeAtomicDocumentBackboneBatch);
 expect(await assembly.admit(scope, parts[0]!)).toBeUndefined();
 const complete = await assembly.admit(scope, parts[1]!);
 expect(complete?.parts).toEqual(parts); expect(complete?.envelopes[0]?.mutation_id).toBe("m");
 db.exec("create table evidence (ord integer primary key, bytes blob not null)");
 for (const [i, part] of parts.entries()) db.query("insert into evidence values (?, ?)").run(i, hotFrame(part));
 for (const law of cases.cases.filter(row => row.kind === "atomic")) {
  const candidate = parts.map(part => part.slice());
  if (law.change === "missing-part") candidate.pop();
  if (law.change === "altered-part") candidate[1]![candidate[1]!.length - 1] ^= 1;
  let result: string;
  if (candidate.length !== parts.length) result = "unavailable";
  else if (law.change === "altered-part") {
   const check = new AtomicDocumentAssembly(scope, wire.decodeAtomicDocumentBackboneBatch);
   await check.admit(scope, candidate[0]!); await expect(check.admit(scope, candidate[1]!)).rejects.toThrow(); result = "invalid";
  } else {
   result = candidate.every((part, i) => (db.query<{same:number}, [Uint8Array, number]>("select bytes = ?1 as same from evidence where ord = ?2").get(hotFrame(part), i)?.same === 1)) ? "match" : "mismatch";
  }
  expect(result, law.id).toBe(law.expected);
 }
 const duplicate = new AtomicDocumentAssembly(scope, wire.decodeAtomicDocumentBackboneBatch);
 await duplicate.admit(scope, parts[0]!);
 await expect(duplicate.admit(scope, parts[0]!)).rejects.toThrow("duplicate part");
 const reversed = new AtomicDocumentAssembly(scope, wire.decodeAtomicDocumentBackboneBatch);
 expect(await reversed.admit(scope, parts[1]!)).toBeUndefined();
 expect((await reversed.admit(scope, parts[0]!))?.parts).toEqual(parts);
 const foreign = new AtomicDocumentAssembly(scope, wire.decodeAtomicDocumentBackboneBatch);
 await expect(foreign.admit({...scope,actor:"b"},parts[0]!)).rejects.toThrow("stale binding");
 const classify=db.query<{result:string},[string,string,string]>(`with r as (select cast(key as integer) pos,value part from json_each(?1)), b as (select value binding from json_each(?2)) select case when (select count(*) from b) != 1 then "invalid" when (select count(*) from r) != (select count(distinct part) from r) then "invalid" when (select count(*) from r) < 2 then "unavailable" when (select count(*) from r) != 2 or exists(select 1 from r where pos != part) then "invalid" when exists(select 1 from b where json_extract(binding,"$.document") != json_extract(?3,"$.document") or json_extract(binding,"$.author") != json_extract(?3,"$.author") or json_extract(binding,"$.operation") != json_extract(?3,"$.operation") or json_extract(binding,"$.revision") != json_extract(?3,"$.revision")) then "unavailable" else "match" end result`);
 for(const law of cases.durableCases){
  const unique=new Set(law.roster).size===law.roster.length,ordered=law.roster.every((part,index)=>part===index),binding=law.bindings[0]!,same=["document","author","operation","revision"].every(key=>binding[key as keyof typeof binding]===law.witness[key as keyof typeof law.witness]);
  const result=law.bindings.length!==1||!unique?"invalid":law.roster.length<parts.length?"unavailable":law.roster.length!==parts.length||!ordered?"invalid":!same?"unavailable":"match";
  const oracle=classify.get(JSON.stringify(law.roster),JSON.stringify(law.bindings),JSON.stringify(law.witness))!.result;
  expect(result,law.id).toBe(law.expected);expect(oracle,law.id).toBe(law.expected);
  if(result==="match")expect(law.roster.every((ordinal,index)=>db.query<{same:number},[Uint8Array,number]>("select bytes = ?1 as same from evidence where ord = ?2").get(hotFrame(parts[ordinal]!),index)?.same===1)).toBe(true);
 }
 db.close();
});
