/** 🧪 Projects the neutral compiler observations through the retained compiler owner. */
import {expect,test} from "bun:test";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {readUnitHistoryV1,unitLearnedPeakMegabytesV1} from "../../🟦️.ts";
import {unitGrantMegabytesV1,UNIT_CEILING_POLICY_V1} from "../🟦️.ts";
import vectors from "./history.json";

const unit={crate:"crate_x",target:"host",final:true};
for(const row of vectors)test(row.name,async()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifacts)throw Error("Owning test artifact directory required");
 const root=await mkdtemp(join(artifacts,"unit-history-"));
 try{
  const path=join(root,"units.jsonl"),lines=row.fields.map(field=>typeof field==="string"?field:JSON.stringify(field));
  await writeFile(path,lines.join("\n")+"\n"+(row.tail?JSON.stringify(row.tail):""));
  const observed=readUnitHistoryV1(path);
  if(row.name==="malformed valid completed row invalidates this ledger"){
   await expect(observed).rejects.toThrow();
   return;
  }
  const actual=unitLearnedPeakMegabytesV1(await observed,unit);
  expect(actual??null).toBe(row.peak);
  if(actual!==undefined)expect(unitGrantMegabytesV1(UNIT_CEILING_POLICY_V1,unit,actual)).toBe(Math.max(4096,Math.ceil(actual*1.1)));
 }finally{await rm(root,{recursive:true,force:true});}
});
