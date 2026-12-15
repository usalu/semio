import {hermeticScratchRootV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {watchCargoSourceDriftV1} from "../🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

test("only confirmed consumed source is checked independently of timestamps",async()=>{
 const base=hermeticScratchRootV1("native-build");if(!base)throw Error("Original diagnostic fixture directory required");const root=mkdtempSync(join(resolve(base),"live-drift-")),db=new Database(":memory:"),digest=createHash("sha256").update("source").digest("hex");
 try{expect(new Ajv({strict:true}).validate(schema,corpus)).toBe(true);for(const row of corpus.cases){const path=join(root,row.name);writeFileSync(path,row.live);utimesSync(path,1,1);const confirmed=new Set<string>(),seen:string[]=[];const stop=watchCargoSourceDriftV1([{path,digest}],Date.now()+100000,drift=>{seen.push(drift.path);},path=>confirmed.has(path));try{if(row.confirmed){confirmed.add(path);stop.check(path);}await new Promise(done=>setTimeout(done,1500));const oracle=db.query("select ?1 and ?2 <> ?3 as retry").get(row.confirmed?1:0,row.live,"source") as {retry:number};expect(Boolean(oracle.retry)).toBe(row.retry);expect(seen.length>0,row.name).toBe(row.retry);}finally{await stop();}}}finally{db.close();rmSync(root,{recursive:true,force:true});}
},15000);

test("a confirmed live source remains watched after its first matching check",async()=>{
 const base=hermeticScratchRootV1("native-build");if(!base)throw Error("Original diagnostic fixture directory required");const root=mkdtempSync(join(resolve(base),"live-watch-")),path=join(root,"source"),digest=createHash("sha256").update("source").digest("hex"),seen:string[]=[];writeFileSync(path,"source");const stop=watchCargoSourceDriftV1([],Date.now(),drift=>{seen.push(drift.path);});
 try{stop.add({path,digest});stop.add({path,digest});await new Promise(done=>setTimeout(done,500));expect(seen).toEqual([]);writeFileSync(path,"changed");await new Promise(done=>setTimeout(done,1500));expect(seen).toEqual([path]);}finally{await stop();rmSync(root,{recursive:true,force:true});}
},5000);
