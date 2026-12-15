import {hermeticScratchRootV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
import {announcedLiveCargoSourceV1,watchCargoSourceDriftV1} from "../🟦️.ts";
import fixture from "./live-origin.json" with {type:"json"};

test("live origin selects only an admitted fresh snapshot target without retained compilation",()=>{
 const schema={type:"object",required:["cases"],additionalProperties:false,properties:{cases:{type:"array",items:{type:"object",required:["name","liveOrigin","fresh","workspace","admitted","snapshot","selected"],additionalProperties:false,properties:{name:{type:"string"},liveOrigin:{type:"boolean"},fresh:{type:"boolean"},workspace:{type:"boolean"},admitted:{type:"boolean"},snapshot:{type:"boolean"},selected:{type:"boolean"}}}}}};
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);const db=new Database(":memory:"),snapshot=resolve("snapshot"),live=resolve("live"),digest="a".repeat(64);
 try{for(const row of fixture.cases){const source=row.workspace?join(snapshot,"crate.rs"):resolve("external.rs"),admitted=new Map(row.admitted?[[source,digest]]:[]),rows=new Map(row.snapshot?[["crate.rs",digest]]:[]),actual=announcedLiveCargoSourceV1(row.liveOrigin?{workspace:live}:undefined,snapshot,resolve("build"),resolve("target"),admitted,rows,{reason:"compiler-artifact",package_id:"path+"+pathToFileURL(join(snapshot,"package")).href+"#crate",fresh:row.fresh,target:{kind:["lib"],src_path:source},filenames:["out.rlib"]});const oracle=db.query("select ?1 and not ?2 and ?3 and ?4 and ?5 as selected").get(+row.liveOrigin,+row.fresh,+row.workspace,+row.admitted,+row.snapshot) as {selected:number};expect(Boolean(actual),row.name).toBe(Boolean(oracle.selected));expect(Boolean(actual),row.name).toBe(row.selected);if(actual)expect(actual).toEqual({path:join(live,"crate.rs"),digest});}}finally{db.close();}
});


test("a live-origin-only announcement schedules an immediate digest check",async()=>{
 const base=hermeticScratchRootV1("native-build");if(!base)throw Error("Original diagnostic fixture directory required");const root=mkdtempSync(join(resolve(base),"live-origin-")),snapshot=join(root,"snapshot"),live=root,source=join(snapshot,"crate.rs"),path=join(live,"crate.rs"),digest=createHash("sha256").update("old").digest("hex"),seen:string[]=[];writeFileSync(path,"new");
 const watcher=watchCargoSourceDriftV1([],Date.now(),mismatch=>{seen.push(mismatch.path);});
 try{const selected=announcedLiveCargoSourceV1({workspace:live},snapshot,join(root,"build"),join(root,"target"),new Map([[source,digest]]),new Map([["crate.rs",digest]]),{reason:"compiler-artifact",package_id:"path+"+pathToFileURL(join(snapshot,"package")).href+"#crate",fresh:false,target:{kind:["lib"],src_path:source},filenames:["out.rlib"]});expect(selected).toBeDefined();watcher.add(selected!);await new Promise(done=>setTimeout(done,1500));expect(seen).toEqual([path]);}finally{await watcher();rmSync(root,{recursive:true,force:true});}
},5000);
