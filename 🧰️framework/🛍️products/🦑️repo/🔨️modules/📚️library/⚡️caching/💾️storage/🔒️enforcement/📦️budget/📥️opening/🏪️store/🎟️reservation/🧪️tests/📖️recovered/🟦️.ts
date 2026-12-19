import {Database} from "bun:sqlite";
import {expect, test} from "bun:test";
import Ajv from "ajv";
import {createNativeStorageJournalProjectionV1} from "../../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import nativeSchema from "../../../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json";
import receiptSchema from "../../../🧬️schema/🔣️.json";
import corpus from "./🧫️fixtures/🔣️.json";
import schema from "./🧬️schema/🔣️.json";

const owner = "repository:graph-store";
type CorpusEvent = {type:string;id?:string;expectedSequence?:number;allocation?:{id:string;owner:string;kind:string;bytes:number;phase:string};state?:{sequence:number;allocations:readonly {id:string;owner:string;kind:string;bytes:number;phase:string}[]}};

function sqliteProjection(row: typeof corpus.cases[number], capacity: number, bytes: number) {
 const db = new Database(":memory:");
 const decode = new Ajv({strict:false});
 const validateEvent = decode.compile({$ref:"#/definitions/Event", definitions:nativeSchema.definitions});
 const validateReceipt = decode.compile(receiptSchema);
 const quote = row.receipt ?? corpus.receipt;
 const trailer = row.trailer ?? "\n";
 db.run("create table charges (id text primary key, owner text, kind text, phase text, bytes integer not null check(bytes > 0))");
 const insert = db.query("insert into charges select json_extract(?1,'$.id'), json_extract(?1,'$.owner'), json_extract(?1,'$.kind'), json_extract(?1,'$.phase'), json_extract(?1,'$.bytes')");
 const used = db.query("select coalesce(sum(bytes),0) bytes, count(*) count from charges");
 let sequence = 0;
 try {
  if (trailer !== "\n" || !validateReceipt(quote) || quote.bytes !== bytes || quote.owner !== owner) return null;
  for (const event of row.events as readonly CorpusEvent[]) {
   if (!validateEvent(event)) return null;
   const data = JSON.stringify(event);
   switch(event.type) {
    case "checkpoint":
     if (sequence !== 0 || (used.get() as {count:number}).count) return null;
     for (const charge of event.state!.allocations) {
      if (charge.kind === "persistent-state" && charge.phase === "retiring") return null;
      insert.run(JSON.stringify(charge));
     }
     sequence = event.state!.sequence;
     if ((used.get() as {bytes:number}).bytes > capacity) return null;
     continue;
    case "reserved":
     if (event.allocation!.phase !== "reserved") return null;
     insert.run(JSON.stringify(event.allocation));
     break;
    case "committed":
    case "retiring":
     if (db.query("update charges set phase=?2 where id=?1 and ((?2='committed' and phase='reserved') or (?2='retiring' and phase!='retiring' and kind!='persistent-state'))").run(event.id!,event.type).changes !== 1) return null;
     break;
    case "retired":
     if (db.query("delete from charges where id=?1 and phase='retiring' and kind!='persistent-state'").run(event.id!).changes !== 1) return null;
     break;
    case "rebudgeted":
    case "regrown":
     if (event.expectedSequence !== sequence || db.query(
      "update charges set bytes=json_extract(?1,'$.bytes') where id=json_extract(?1,'$.allocation.id') and owner=json_extract(?1,'$.allocation.owner') and kind='artifact-publication' and kind=json_extract(?1,'$.allocation.kind') and phase='committed' and phase=json_extract(?1,'$.allocation.phase') and bytes=json_extract(?1,'$.allocation.bytes') and ((?2='rebudgeted' and json_extract(?1,'$.bytes')<bytes) or (?2='regrown' and json_extract(?1,'$.bytes')>bytes))"
     ).run(data,event.type).changes !== 1) return null;
     break;
    default: throw Error(event.type);
   }
   if (!Number.isSafeInteger(++sequence) || (used.get() as {bytes:number}).bytes > capacity) return null;
  }
  return db.query("select 1 from charges where id=?1 and owner=?2 and kind='artifact-publication' and phase='committed' and bytes=?3").get(quote.allocation,owner,bytes) ? sequence : null;
 } catch {
  return null;
 } finally {
  db.close();
 }
}

test("recovered graph reservation agrees with independent schema and SQLite history", () => {
 const ajv = new Ajv({strict:true});
 expect(ajv.compile(schema)(corpus)).toBe(true);
 const admitReceipt = ajv.compile(receiptSchema), project = createNativeStorageJournalProjectionV1();
 for (const row of corpus.cases) {
  const capacity = corpus.capacityBytes, bytes = row.artifactBytes ?? corpus.artifactBytes, quote = row.receipt ?? corpus.receipt;
  let retained: number | null = null;
  try {
   if (admitReceipt(quote) && quote.owner === owner && quote.bytes === bytes) {
    const text = row.events.map(event => JSON.stringify(event)).join("\n") + (row.trailer ?? "\n");
    const state = project.project({version:1,text,root:"/repository",capacityBytes:capacity},() => {});
    if (state.allocations.some(value => value.id === quote.allocation && value.owner === owner && value.phase === "committed" && value.kind === "artifact-publication" && value.bytes === bytes)) {
     retained = state.sequence;
    }
   }
  } catch {}
  expect(retained,row.id).toBe(row.sequence);
  expect(sqliteProjection(row,capacity,bytes),row.id).toBe(row.sequence);
 }
});
