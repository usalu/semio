import {describe,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vectors from "./🧫️vectors.json" with {type:"json"};
import {offloadWitnessPathsV1} from "../../🗺️paths/🟦️.ts";
import {offloadVerdictKeyV1,planOffloadMemoisedV1,readOffloadVerdictV1,recallOffloadVerdictV1,writeOffloadVerdictV1} from "../🟦️.ts";

const scratch:string[]=[],fresh=():string=>{const path=mkdtempSync(join(tmpdir(),"verdicts-"));scratch.push(path);return path;};
const unit=(root:string,extra:readonly string[]=[])=>{
 mkdirSync(join(root,"src"),{recursive:true});writeFileSync(join(root,"src","lib.rs"),"pub fn a(){}\n");writeFileSync(join(root,"Cargo.toml"),"[package]\nname=\"c\"\n");
 return{args:["--crate-name","c","--edition=2021","src/lib.rs","--crate-type","lib","--emit=metadata","--out-dir","out",...extra],environment:{CARGO_MANIFEST_DIR:root,CARGO_PKG_NAME:"c",CARGO_PKG_VERSION:"1.0.0",CARGO_CRATE_NAME:"c"},cwd:root};
};

describe("offload verdict memo",()=>{
 test("the key is the digest of the independent oracle and the witness files are the ones of the vectors",()=>{
  const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️vectors.json")],{encoding:"utf8"});
  expect(oracle.status).toBe(0);
  const keys=vectors.cases.map(row=>{
   const environment=row.environment as Record<string,string>;
   expect(offloadWitnessPathsV1(row.args,environment,row.cwd),row.name).toEqual(row.witness);
   return offloadVerdictKeyV1({args:row.args,environment,cwd:row.cwd,recorded:row.recorded,stat:()=>vectors.stat});
  });
  expect(keys).toEqual(JSON.parse(oracle.stdout));
 });
 test("a unit is judged once: the decline is written once, answered from the memo and a changed input is judged again",()=>{
  for(const dir of scratch.splice(0))rmSync(dir,{recursive:true,force:true});
  const root=fresh(),directory=join(fresh(),"memo"),base=unit(root),input={...base,environment:{...base.environment,CARGO_STRAY:root+"-sibling"}};
  const first=planOffloadMemoisedV1({...input,directory});
  expect("declined" in first&&first.declined).toBe("unmapped-path");
  expect("memoised" in first).toBe(false);
  expect(readdirSync(directory).filter(name=>name.endsWith(".json")).length).toBe(1);
  const second=planOffloadMemoisedV1({...input,directory});
  expect("declined" in second&&second.declined).toBe("unmapped-path");
  expect("declined" in second&&"memoised" in second&&second.memoised).toBe(true);
  expect(recallOffloadVerdictV1({...input,directory})?.memoised).toBe(true);
  expect(readdirSync(directory).filter(name=>name.endsWith(".json")).length).toBe(1);
  const later=new Date(Date.now()+60000);writeFileSync(join(root,"src","lib.rs"),"pub fn a(){}\npub fn b(){}\n");utimesSync(join(root,"src","lib.rs"),later,later);
  expect(recallOffloadVerdictV1({...input,directory})).toBeUndefined();
  const third=planOffloadMemoisedV1({...input,directory});
  expect("declined" in third&&"memoised" in third).toBe(false);
  expect(readdirSync(directory).filter(name=>name.endsWith(".json")).length).toBe(2);
  expect(recallOffloadVerdictV1({...input,environment:{...input.environment,CARGO_PKG_VERSION:"2.0.0"},directory})).toBeUndefined();
  expect(recallOffloadVerdictV1({...input,directory:undefined})).toBeUndefined();
 });
 test("a plan and a decline of another reason are never remembered, and the memo keeps its bound",()=>{
  const directory=join(fresh(),"memo");
  writeOffloadVerdictV1(directory,"a".repeat(64),{declined:"inputs-too-large",detail:"x"});
  expect(readOffloadVerdictV1(directory,"a".repeat(64))).toBeUndefined();
  for(const index of [0,1,2,3]){writeOffloadVerdictV1(directory,String(index).repeat(64),{declined:"not-portable",detail:"d"+index},2);utimesSync(join(directory,String(index).repeat(64)+".json"),new Date(1000+index*1000),new Date(1000+index*1000));}
  const kept=readdirSync(directory).filter(name=>name.endsWith(".json"));
  expect(kept.length).toBeLessThanOrEqual(3);
  expect(existsSync(join(directory,"3".repeat(64)+".json"))).toBe(true);
  expect(existsSync(join(directory,"0".repeat(64)+".json"))).toBe(false);
 });
});
