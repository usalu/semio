import {hermeticScratchRootV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import {selectedLiveCargoWorkspaceLockV1,watchCargoSourceDriftV1,liveCargoOriginMismatchV1} from "../🟦️.ts";
import fixture from "./workspace-lock.json" with {type:"json"};

test("selected workspace lock is fenced only when backed by the snapshot",()=>{
 const db=new Database(":memory:"),snapshot=resolve("snapshot"),live=resolve("live"),digest=createHash("sha256").update("old").digest("hex");
 try{for(const row of fixture.cases){const root=row.inside?join(snapshot,"hub"):resolve("outside"),rows=new Map(row.row?[["hub/Cargo.lock",digest]]:[]),actual=selectedLiveCargoWorkspaceLockV1(row.origin?{workspace:live}:undefined,snapshot,row.selected?root:undefined,row.resolver,rows);const oracle=db.query("select ?1 and ?2 and ?3 and not ?4 and ?5 as watch").get(+row.origin,+row.selected,+row.inside,+row.resolver,+row.row) as {watch:number};expect(Boolean(actual),row.name).toBe(Boolean(oracle.watch));expect(Boolean(actual),row.name).toBe(row.watch);if(actual)expect(actual).toEqual({path:join(live,"hub","Cargo.lock"),digest});}}finally{db.close();}
});

test("a previously changed selected lock is checked immediately",async()=>{
 const base=hermeticScratchRootV1("native-build");if(!base)throw Error("Original diagnostic fixture directory required");const root=mkdtempSync(join(resolve(base),"workspace-lock-")),live=join(root,"live"),snapshot=join(root,"snapshot"),workspace=join(snapshot,"hub"),path=join(live,"hub","Cargo.lock"),expected=createHash("sha256").update("old").digest("hex"),observed=createHash("sha256").update("new").digest("hex");mkdirSync(join(live,"hub"),{recursive:true});writeFileSync(path,"new");const seen:unknown[]=[];const watcher=watchCargoSourceDriftV1([],Date.now()+100000,mismatch=>{seen.push(mismatch);});
 try{const selected=selectedLiveCargoWorkspaceLockV1({workspace:live},snapshot,workspace,false,new Map([["hub/Cargo.lock",expected]]));expect(selected).toBeDefined();watcher.add(selected!);await new Promise(done=>setTimeout(done,1500));expect(seen).toEqual([{path,expected,observed}]);const error=liveCargoOriginMismatchV1(seen[0] as {path:string;expected:string;observed:string});expect(error.message).toContain(expected);expect(error.message).toContain(observed);}finally{await watcher();rmSync(root,{recursive:true,force:true});}
},5000);
