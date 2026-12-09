/** 🔗️ Contract: binding the dependencies of a snapshot lane never replaces a resolving `node_modules` link of the lane, whether it names a generation of its own or the one the live checkout shares (generations are checkout-neutral), so a snapshot run binds once and keeps that generation across graph reads and restarts; a lane without a folder is bound to the live generation as before. */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {snapshotBindDependenciesV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratches:string[]=[];
afterAll(()=>{for(const path of scratches)rmSync(path,{recursive:true,force:true});});
const classify=(path:string,own:string)=>JSON.parse(Bun.spawnSync([requireTestToolV1("python"),"-I",join(import.meta.dir,"🐍️.py"),path,own]).stdout.toString()) as string;

for(const row of fixture.cases)test(row.name,async()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"bind-")));scratches.push(base);
 const live=join(base,"live"),lane=join(base,"lane"),liveGeneration=join(base,"generation-live"),ownGeneration=join(base,"generation-own");
 for(const directory of [live,lane,liveGeneration,ownGeneration])mkdirSync(directory);
 writeFileSync(join(liveGeneration,"left-pad"),"x");writeFileSync(join(ownGeneration,"left-pad"),"y");
 if((row as {live?:string}).live==="folder"){mkdirSync(join(live,"node_modules"));writeFileSync(join(live,"node_modules","left-pad"),"x");}
 else symlinkSync(liveGeneration,join(live,"node_modules"));
 if(row.lane==="live-generation")symlinkSync(liveGeneration,join(lane,"node_modules"));
 if(row.lane==="own-generation")symlinkSync(ownGeneration,join(lane,"node_modules"));
 await snapshotBindDependenciesV1(live,lane);await snapshotBindDependenciesV1(live,lane);
 expect(classify(join(lane,"node_modules"),ownGeneration)).toBe(row.after);
});
