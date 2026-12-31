/** 🏎️ Avoids re-allocating non-selected STEP arguments after the native decoder has validated them. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname, resolve} from "node:path";
import {prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {railOwnerPath} from "./ifc4-rail-depth-transport.ts";

const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const scanner=resolve(dirname(railOwnerPath),"wall-large-source.ts");
const reader=resolve(prototype,"../🚪️io/step-reader.ts");
const sourceEdits=resolve(prototype,"source-edits.ts");

function once(text:string,from:string,to:string):string {
  assert.equal(text.split(from).length,2,from);
  return text.replace(from,()=>to);
}

/** 🔗 Shares the same statement-boundary scan with exact IFC4.3 source edits. */
export function fastRailScanUpdates(base:ReadonlyMap<string,string>):Map<string,string> {
  const updates=new Map(base),before=updates.get(scanner);
  assert.ok(before);
  const oldReader=updates.get(reader)??readFileSync(reader,"utf8");
  const oldEdits=updates.get(sourceEdits)??readFileSync(sourceEdits,"utf8");
  assert.equal(digest(oldReader),"5083577b5647fe5ee3968d7bf805b6996ed4aa3820a1a19cc7d592314c35aec7");
  assert.equal(digest(oldEdits),"d2a49009ae88e83eaf3653558e144c4b8c471c2faa94583046865d13dcea5063");
  const method=`
 /** 🧭 Advances to the end of the current STEP statement across quoted data and comments. */
 async skipStatementTail(phase:string):Promise<void>{
  let checkpoint=this.at;
  while(this.at<this.text.length){
   const char=this.text[this.at];
   if(char===";"){this.at++;return;}
   if(char==="'")await this.string();
   else if(char==='"')await this.value(0);
   else if(this.text.startsWith("/*",this.at))await this.skip();
   else this.at++;
   if(this.at-checkpoint>=4096){
    checkpoint=this.at;
    await this.checkpoint(phase);
   }
  }
  this.fail("step.syntax","Expected statement terminator");
 }
`;
  updates.set(reader,once(oldReader," async skip():Promise<void>{",method+" async skip():Promise<void>{"));
  const first=oldEdits.indexOf("async function statementEnd("),last=oldEdits.indexOf("function sectionStationMeasure(",first);
  assert.ok(first>0&&last>first);
  updates.set(sourceEdits,oldEdits.slice(0,first)+oldEdits.slice(last));
  updates.set(sourceEdits,updates.get(sourceEdits)!.replaceAll('await statementEnd(reader);','await reader.skipStatementTail("source-edit-scan");'));
  const scanned=once(before,'r.at=from;const e=await r.entity();if(e.id!==id||e.name!==name||e.complex?.length)fail();continue;',
    'await r.skipStatementTail("rail-large-scan-tail");continue;');
  updates.set(scanner,once(scanned,"const from=r.at,id=await r.id();","const id=await r.id();"));
  return updates;
}
