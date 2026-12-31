/** 🧪 Projects both proposed R326 changes over the staged R325 source map. */
import assert from "node:assert/strict";
import {updates as base,plan as basePlan} from "./ifc-standalone-r325-portable.ts";
import {r326Changes,r326Run} from "./ifc-r326-source.ts";

const extra=r326Changes(base),files=new Map(basePlan.map(row=>[row.file,row]));
for(const row of extra.plan){
  const before=files.get(row.file);
  if(before)assert.equal(row.before,before.after);
  files.set(row.file,{...row,before:before?.before??row.before});
}
await r326Run({updates:new Map([...base,...extra.updates]),plan:[...files.values()]});
