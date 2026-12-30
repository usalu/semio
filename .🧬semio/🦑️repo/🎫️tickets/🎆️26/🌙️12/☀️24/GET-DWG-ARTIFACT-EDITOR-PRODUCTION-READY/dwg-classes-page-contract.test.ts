import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import data from "./dwg-classes-page-contract.json" with {type:"json"};
const db=new Database(":memory:");
db.exec("CREATE TABLE byte(page INTEGER, pos INTEGER, value INTEGER)");
const write=db.query("INSERT INTO byte VALUES(?,?,?)");
const read=db.query("SELECT value FROM byte WHERE pos=? ORDER BY page DESC LIMIT 1");
function independent(row:any) {
 if(row.sections.reduce((n:number,s:any)=>n+s.size,0)>row.budget)return {error:"budget"};
 if(!row.sections.length)return {error:"missing"};
 const first=row.sections[0]; if(first.pages.some((p:any)=>p.error))return {error:"page"};
 db.exec("DELETE FROM byte");
 for(const [index,page] of first.pages.entries())for(const [i,value] of page.bytes.entries())
  if(page.at+i<first.size)write.run(index,page.at+i,value);
 return {bytes:Array.from({length:first.size},(_,i)=>(read.get(i) as any)?.value??0)};
}
function incremental(row:any, cancelAfter=Infinity) {
 if(row.sections.reduce((n:number,s:any)=>n+s.size,0)>row.budget)return {error:"budget"};
 if(!row.sections.length)return {error:"missing"};
 const first=row.sections[0], output:number[]=[];let turns=0;
 for(const p of first.pages){
  if(turns++===cancelAfter)return {cancelled:true};
  if(p.error)return {error:"page"};
  while(output.length<Math.min(p.at,first.size))output.push(0);
  for(let i=0;i<p.bytes.length&&p.at+i<first.size;i++)output[p.at+i]=p.bytes[i];
 }
 while(output.length<first.size)output.push(0);
 return {bytes:output};
}
test("neutral assembly cases agree with independent SQLite last-page semantics",()=>{
 for(const row of data.cases){
  const wanted="error" in row ? {error:row.error} : {bytes:row.expect};
  expect(independent(row)).toEqual(wanted);
  expect(incremental(row)).toEqual(wanted);
 }
});
test("cancellation between decoded pages does not publish",()=>{
 const row=data.cases.find(x=>x.name==="out-of-order")!;
 expect(incremental(row,1)).toEqual({cancelled:true});
 expect(incremental(row)).toEqual({bytes:row.expect});
});
