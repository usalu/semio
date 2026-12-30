/** 🧪 Projects both R323 changes over R322 without editing ordinary sources. */
import assert from "node:assert/strict";
import {updates as base,plan as basePlan} from "./ifc-standalone-r322-portable.ts";
import {r323Candidate,r323Command} from "./ifc-r323-source.ts";

const extra=r323Candidate(base);
const files=new Map(basePlan.map(row=>[row.file,row]));
for(const row of extra.plan){
  const previous=files.get(row.file);
  if(previous)assert.equal(row.before,previous.after);
  files.set(row.file,{...row,before:previous?.before??row.before});
}
await r323Command({updates:new Map([...base,...extra.updates]),plan:[...files.values()]});
