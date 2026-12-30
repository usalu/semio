import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import inline from "../../../../../../../✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔬️analysis/🧪️tests/inline.json";

type Row={severity:"error"|"warning"|"info";code:string;message:string;entityId?:string;register?:string};
function encode(rows:Row[],limit:number,prioritize:boolean){
 let text=`{"total":${rows.length},"findings":[`,first=text.length,calls=0;
 const append=(row:Row)=>{calls++;const value=JSON.stringify(row),separator=Number(text.length>first);if(Buffer.byteLength(value)+separator+2>limit-Buffer.byteLength(text))return false;if(separator)text+=",";text+=value;return true};
 const complete=rows.every(append);if(!complete&&prioritize){text=text.slice(0,first);for(const severity of ["error","warning","info"])for(const row of rows)if(row.severity===severity)append(row)}
 return {text:text+"]}",complete,calls};
}
test("deferred partial work keeps fallback output and avoids unnecessary second pass",()=>{
 const lang=inline.locales.en;const rows:Row[]=[{severity:"warning",code:"meta.empty_title",message:lang.baseline,register:"meta"}];
 for(let i=1;i<=inline.requirementCount;i++){const id=inline.idPrefix+String(i).padStart(6,"0");rows.push({severity:"warning",code:"requirement.orphan",message:lang.prefix+id+lang.suffix,entityId:id,register:"requirements"})}
 const original=encode(rows,inline.limit,true),probe=encode(rows,inline.limit,false);
 expect(probe.complete).toBe(false);expect(original.calls-probe.calls).toBe(rows.length);
 const later=encode(rows,inline.limit,true);expect(later.text).toBe(original.text);
 const db=new Database(":memory:");db.run("create table rows (ordinal integer, severity text)");rows.forEach((row,i)=>db.run("insert into rows values (?,?)",[i,row.severity]));
 const order=db.query("select ordinal from rows order by case severity when 'error' then 0 when 'warning' then 1 else 2 end,ordinal").all() as {ordinal:number}[];
 expect(order.map(x=>rows[x.ordinal])).toEqual(rows);db.close();
});

test("deferred refusal preserves the SQL severity-first fallback",()=>{
 const rows:Row[]=[{severity:"warning",code:"w",message:"w".repeat(30)},{severity:"error",code:"e",message:"e".repeat(30)},{severity:"info",code:"i",message:"i".repeat(30)}];
 const db=new Database(":memory:");db.run("create table rows (ordinal integer, severity text)");rows.forEach((row,i)=>db.run("insert into rows values (?,?)",[i,row.severity]));
 const sorted=(db.query("select ordinal from rows order by case severity when 'error' then 0 when 'warning' then 1 else 2 end,ordinal").all() as {ordinal:number}[]).map(x=>rows[x.ordinal]!);
 const cap=150,original=encode(rows,cap,true),deferred=encode(rows,cap,true);expect(original.complete).toBe(false);expect(deferred.text).toBe(original.text);
 const kept=JSON.parse(deferred.text).findings as Row[];expect(kept).toEqual(sorted.slice(0,kept.length));expect(kept[0]?.severity).toBe("error");db.close();
});
