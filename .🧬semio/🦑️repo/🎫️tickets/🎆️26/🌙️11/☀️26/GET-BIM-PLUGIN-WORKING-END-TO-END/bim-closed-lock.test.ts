import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { landClosedLockV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧺️batch/🟦️.ts";
import { landClosureIdentityV1,landHashV1,landLockGroupIdentityV1,landStageReceiptV1,type LandChangesetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import cases from "./bim-closed-lock-vectors.json";

const bytes = Buffer.from("pinned");
const hash = landHashV1(bytes);
function change(id:string,path:string):LandChangesetV1 {
  const stage = {version:1 as const,id,title:id,lane:"bim-release",bases:{[path]:null},deletes:[]};
  return {stage,entries:[{path,base:null,op:"write",after:hash,area:"cargo"}],bytes:new Map([[path,bytes]])};
}

test("complete closed native lock groups can be verified without applying a landing",()=>{
  using database = new Database(":memory:");
  const oracle = database.query(`select count(*)=2 and count(distinct json_extract(value,'$.path'))=2
    and coalesce(sum(json_extract(value,'$.receiptCorrect')),0)=2 as accepted from json_each(?1)`);
  for (const row of cases) {
    const source = change("bim-source", "product/Cargo.toml");
    const closure = landClosureIdentityV1([source]);
    const staged = {...source,stage:{...source.stage,closure}};
    const receipt = landStageReceiptV1(staged);
    const first = change("slice-one","product/Cargo.lock");
    const second = change("slice-two",row.include==="overlapping-path"?"product/Cargo.lock":"runtime/Cargo.lock");
    const common = {closure,after:[source.stage.id],requires:{[source.stage.id]:receipt},sourcePins:{},manifestInventory:hash};
    const slices = [first,second].map((lock,index)=>({...lock,stage:{...lock.stage,...common,...(row.include==="mismatched-receipt"&&index===1?{requires:{[source.stage.id]:hash}}:{})}}));
    const lockGroup = {count:2,sha256:landLockGroupIdentityV1(slices)};
    const closed = slices.map(lock=>({...lock,stage:{...lock.stage,lockGroup}}));
    const presented = row.include==="first-only"?closed.slice(0,1):closed;
    expect(Boolean(landClosedLockV1([staged,...presented]))).toBe(row.expected);
    const data=presented.map(lock=>({path:lock.entries[0]!.path,receiptCorrect:Number(lock.stage.requires[source.stage.id]===receipt)}));
    expect(Boolean((oracle.get(JSON.stringify(data)) as {accepted:number}).accepted)).toBe(row.expected);
  }
});
