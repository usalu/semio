import {test, expect} from "bun:test";
import {mkdtempSync,mkdirSync,writeFileSync,utimesSync,existsSync,rmSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pruneLaneStampsV1,staleStampsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧾️stamps/🟦️.ts";
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"stamps-neutral.json"),"utf8"));
test("bounded stamp pruning removes only stale memo files",()=>{
 const root=mkdtempSync(join(import.meta.dir,"🗑️generated","stamps-"));
 try {
  const folder=join(root,"l","lane","m","aa");mkdirSync(folder,{recursive:true});
  for(const row of fixture.rows){const p=join(folder,row.name);writeFileSync(p,row.contents);const t=(fixture.nowMs-row.ageMs)/1000;utimesSync(p,t,t);}
  const outside=join(root,"l","lane","outside");writeFileSync(outside,"keep");
  const policy={maximumFiles:fixture.maximumFiles,maximumAgeMilliseconds:fixture.maximumAgeMilliseconds};
  const rows=fixture.rows.map((r:{name:string;ageMs:number})=>({path:r.name,mtimeMs:fixture.nowMs-r.ageMs}));
  expect(staleStampsV1(rows,policy,fixture.nowMs)).toEqual(fixture.removed);
  expect(pruneLaneStampsV1(root,{dryRun:true,nowMs:fixture.nowMs,policy}).files).toBe(2);
  expect(fixture.rows.every((r:{name:string})=>existsSync(join(folder,r.name)))).toBe(true);
  expect(pruneLaneStampsV1(root,{dryRun:false,nowMs:fixture.nowMs,policy}).files).toBe(2);
  expect(fixture.removed.every((n:string)=>!existsSync(join(folder,n)))).toBe(true);
  expect(existsSync(join(folder,"fresh"))&&readFileSync(outside,"utf8")==="keep").toBe(true);
 } finally {rmSync(root,{recursive:true,force:true});}
});
