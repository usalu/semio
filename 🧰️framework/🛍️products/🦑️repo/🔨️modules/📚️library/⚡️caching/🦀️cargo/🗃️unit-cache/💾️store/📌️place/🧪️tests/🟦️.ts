/** 🧪️ Laws of `placeRecordV1`: a record is published although the temporary directory of the cache cannot be used (it may be another volume), nothing is left beside it, and only dead placements are dropped. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {UNIT_CACHE_POLICY_V1} from "../../../🔏️key/🟦️.ts";
import {claimUnitV1} from "../../../🧹️gc/🪢️supersession/🙋️claim/🟦️.ts";
import {pruneEntriesV1} from "../../🟦️.ts";
import {dropDeadPlacementV1,isPlacementV1,placeRecordV1} from "../🟦️.ts";
import corpus from "./🔣️.json";

const layout=UNIT_CACHE_POLICY_V1.layout,base=mkdtempSync(join(tmpdir(),"unit-place-"));
afterAll(()=>{rmSync(base,{recursive:true,force:true});});

test("a record is placed under its time with nothing left beside it",()=>{
 for(const[index,row]of corpus.records.entries()){
  const directory=join(base,"records"+index);mkdirSync(directory);
  const name=placeRecordV1(directory,row.createdMs,"{}");
  expect(name).toMatch(new RegExp(row.name,"u"));
  expect(readdirSync(directory)).toEqual([name]);
  expect(readFileSync(join(directory,name),"utf8")).toBe("{}");
 }
});

test("a failed placement throws and leaves nothing",()=>{
 const directory=join(base,"absent");
 expect(()=>placeRecordV1(directory,1,"{}")).toThrow();
 expect(existsSync(directory)).toBe(false);
});

test("a unit is claimed although the temporary directory is unusable",()=>{
 const root=join(base,"claim"),key="ab".repeat(32),directory=join(root,layout.entries,key.slice(0,2),key);
 mkdirSync(directory,{recursive:true});writeFileSync(join(root,layout.temporary),"not a directory");
 writeFileSync(join(directory,"000000000000001-aaaaaa.json"),JSON.stringify({slot:"s",createdMs:1}));
 expect(claimUnitV1(root,key,{nowMs:1_000_000})).toBe(true);
 const names=readdirSync(directory);expect(names).toHaveLength(1);
 expect(JSON.parse(readFileSync(join(directory,names[0]!),"utf8")).createdMs).toBe(1_000_000);
});

test("only placements are placements, and only dead ones are dropped",()=>{
 for(const row of corpus.names)expect(isPlacementV1(row.name)).toBe(row.placement);
 for(const[index,row]of corpus.dead.entries()){
  const path=join(base,"dead"+index+".tmp"),nowMs=Date.now();writeFileSync(path,"");utimesSync(path,new Date(nowMs-row.ageMs),new Date(nowMs-row.ageMs));
  expect(dropDeadPlacementV1(path,nowMs,row.maximumMs)).toBe(row.dropped);expect(existsSync(path)).toBe(!row.dropped);
 }
});

test("pruning leaves a record that is still being written",()=>{
 const root=join(base,"prune"),directory=join(root,layout.entries,"cd","cd".repeat(32));mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,"0123456789abcdef.tmp"),"{\"half");
 pruneEntriesV1(root,Date.now());
 expect(readdirSync(directory)).toEqual(["0123456789abcdef.tmp"]);
});
