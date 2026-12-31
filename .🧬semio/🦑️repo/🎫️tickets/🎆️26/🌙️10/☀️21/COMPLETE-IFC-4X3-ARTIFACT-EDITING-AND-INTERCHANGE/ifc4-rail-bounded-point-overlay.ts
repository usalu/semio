/** 📐 Keeps full STEP admission and accelerates only the bounded Cartesian point spelling. */
import assert from "node:assert/strict";
import {resolve,dirname} from "node:path";
import {prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {railOwnerPath} from "./ifc4-rail-depth-transport.ts";

const reader=resolve(prototype,"../🚪️io/step-reader.ts");
const scanner=resolve(dirname(railOwnerPath),"wall-large-source.ts");

function once(text:string,from:string,to:string):string {
  assert.equal(text.split(from).length,2,from);
  return text.replace(from,()=>to);
}

/** 🪶 Retains the complete general parser as the fallback behind the bounded point spelling. */
export function boundedPointRailUpdates(base:ReadonlyMap<string,string>):Map<string,string> {
  const updates=new Map(base),before=updates.get(scanner),original=updates.get(reader);
  assert.ok(before&&original);
  const number=String.raw`[+-]?\d{1,14}(?:\.\d{0,14}(?:[Ee][+-]?\d{1,3})?)?`;
  const tail=String.raw`^ *\( *\( *${number} *, *${number} *(, *${number} *)?\) *\) *;`;
  const method=`
 /** 📍 Consumes a bounded two- or three-coordinate point already checked by the native decoder. */
 async skipSimpleCartesianPoint():Promise<boolean>{
  if(this.depth<1||this.numeric<35)return false;
  const match=simpleCartesianPointTail.exec(this.text.slice(this.at,this.at+256));
  if(!match)return false;
  const old=this.values,count=match[1]?4:3;
  if(old+count>this.valueLimit)return false;
  this.values=old+count;
  this.at+=match[0].length;
  if(Math.floor(old/this.batch)!==Math.floor(this.values/this.batch))
   await ifcCheckpoint(this.control,"parse-values",this.origin(),this.source.originalLength);
  await this.checkpoint("parse-number");
  return true;
 }
`;
  let next=once(original,"export class IfcStepReader {","const simpleCartesianPointTail=new RegExp("+JSON.stringify(tail)+");\n\nexport class IfcStepReader {");
  next=once(next,' async skipStatementTail(phase:string):Promise<void>{',method+' async skipStatementTail(phase:string):Promise<void>{');
  updates.set(reader,next);
  let scoped=once(before,'const id=await r.id();','const from=r.at,id=await r.id();');
  scoped=once(scoped,'await r.skipStatementTail("rail-large-scan-tail");continue;',
    'if(name==="IFCCARTESIANPOINT"&&await r.skipSimpleCartesianPoint())continue;r.at=from;const e=await r.entity();if(e.id!==id||e.name!==name||e.complex?.length)fail();continue;');
  updates.set(scanner,scoped);
  return updates;
}
