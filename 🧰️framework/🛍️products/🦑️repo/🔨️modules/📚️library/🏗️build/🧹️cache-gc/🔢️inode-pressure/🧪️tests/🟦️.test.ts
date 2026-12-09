import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {inodePressureBoundaryV1,inodePressureEligibleV1,inodePressureFactsV1,inodeVolumeValidV1,parseInodePressureV1,inodePressurePlansV1,removeInodePressureUnitV1} from "../🟦️.ts";
import {existsSync,mkdirSync,mkdtempSync,renameSync,rmSync,statSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";

test("inode pressure requires a current shortfall and a protected eligible unit",()=>{
 const db=new Database(":memory:");try{for(const row of schema.vectors){const oracle=db.query<{value:number},[number,number|null,number,number,number,number,number]>("select (? <> 0 and ? < ? and ? = 0 and ? <> 0 and ? = 0 and ? = 0) as value").get(Number(row.sameDevice),row.free,row.floor,Number(row.held),Number(row.quiet),Number(row.pinned),Number(row.mounted))!;expect(inodePressureEligibleV1(row),row.id).toBe(row.select);expect(Boolean(oracle.value),row.id).toBe(row.select);}}finally{db.close();}
});

test("the target is closed, absolute and restricted to a readiness-owned path",()=>{
 const path=resolve(".cache"),valid={path,device:"123",floor:20};expect(parseInodePressureV1(JSON.stringify(valid),[path])).toEqual(valid);
 for(const value of [{...valid,path:resolve("other")},{...valid,device:"-1"},{...valid,floor:0},{...valid,extra:true}])expect(()=>parseInodePressureV1(JSON.stringify(value),[path])).toThrow();
});

test("the floor and measured free inodes cannot exceed a known inode total",()=>{
 expect(inodeVolumeValidV1(4,100,10)).toBe(true);expect(inodeVolumeValidV1(4,null,10)).toBe(true);expect(inodeVolumeValidV1(4,9,10)).toBe(false);expect(inodeVolumeValidV1(101,100,10)).toBe(false);
});

test("the pressure plan is bounded, oldest first and preserves held and pinned units",()=>{
 const units=Array.from({length:40},(_,i)=>({name:String(i).padStart(2,"0"),bytes:1,recencyMs:i,...i===0?{held:"live"}:{}})),target={id:schema.owner,kind:"area" as const,budgetBytes:1000,unusedAgeMs:null,quietMs:10,units},base={id:schema.owner,kind:"area" as const,totalBytes:40,budgetBytes:1000,retainedBytes:40,overBudgetBytes:0,removals:[],kept:[]},plan=inodePressurePlansV1([target],[base],100)[0]!;
 expect(plan.removals.length).toBe(schema.maximumUnits);expect(plan.removals[0]!.name).toBe("01");expect(plan.removals.some(row=>row.name==="00")).toBe(false);expect(inodePressurePlansV1([{...target,pinned:true}],[base],100)[0]!.removals).toEqual([]);
});

test.skipIf(process.platform!=="linux"&&process.platform!=="darwin")("descriptor-owned removal refuses cancellation and never follows links",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"inode-descriptor-"));
 try{
  const unit=join(root,"unit"),foreign=join(root,"foreign"),marker=join(foreign,"keep");mkdirSync(unit);mkdirSync(foreign);writeFileSync(marker,"keep");writeFileSync(join(unit,"owned"),"owned");symlinkSync(foreign,join(unit,"link"));
  const controller=new AbortController(),input={unit,device:String(statSync(root,{bigint:true}).dev),boundary:()=>{},signal:controller.signal,maximumEntries:100,progress:async()=>{}};
  controller.abort(Error("cancelled"));await expect(removeInodePressureUnitV1(input)).rejects.toThrow("cancelled");expect(existsSync(join(unit,"owned"))).toBe(true);
  await expect(removeInodePressureUnitV1({...input,device:"0",signal:new AbortController().signal})).rejects.toThrow("changed");expect(existsSync(join(unit,"owned"))).toBe(true);
  const interrupted=new AbortController();await expect(removeInodePressureUnitV1({...input,signal:interrupted.signal,progress:async()=>{interrupted.abort(Error("checkpoint"));}})).rejects.toThrow("checkpoint");expect(existsSync(join(unit,"owned"))).toBe(true);
  await removeInodePressureUnitV1({...input,signal:new AbortController().signal});expect(existsSync(unit)).toBe(false);expect(existsSync(marker)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="linux")("Linux inode pressure binds real volume and unit identities and removes only its unit",async()=>{
 const scratch=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"inode-pressure-"));
 try{
  const path=join(scratch,"volume"),unit=join(path,"unit"),foreign=join(scratch,"foreign"),link=join(path,"link");
  mkdirSync(unit,{recursive:true});mkdirSync(foreign);symlinkSync(foreign,link);
  const device=statSync(path,{bigint:true}).dev,target={path,device:String(device),floor:1};
  expect(inodePressureFactsV1(target)).not.toBeNull();
  expect(inodePressureFactsV1({...target,device:String(device+1n)})).toBeNull();
  const boundary=inodePressureBoundaryV1(target,path,unit);
  expect(boundary).not.toThrow();
  expect(()=>inodePressureBoundaryV1(target,path,link)).toThrow();
  renameSync(unit,join(path,"prior-unit"));mkdirSync(unit);
  expect(boundary).toThrow("inode-volume-changed-during-removal");
  const marker=join(foreign,"retained");
  writeFileSync(marker,"retained");
  writeFileSync(join(unit,"removable"),"one unit");
  symlinkSync(foreign,join(unit,"external-link"));
  const signal=new AbortController().signal;
  await removeInodePressureUnitV1({unit,device:String(device),boundary:inodePressureBoundaryV1(target,path,unit),signal,maximumEntries:100,progress:async()=>{}});
  expect(existsSync(unit)).toBe(false);
  expect(existsSync(marker)).toBe(true);
  expect(existsSync(join(path,"prior-unit"))).toBe(true);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});
