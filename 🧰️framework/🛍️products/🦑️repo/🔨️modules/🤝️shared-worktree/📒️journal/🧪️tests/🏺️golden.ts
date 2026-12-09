import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative} from "node:path";
import {appendEventsV1,type FleetEventV1} from "../🟦️.ts";
import golden from "./🧫️fixtures/golden-store.json" with {type:"json"};

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the TypeScript client reproduces the golden store that the Rust client must reproduce too",async()=>{
 const store=mkdtempSync(join(tmpdir(),"golden-"));roots.push(store);
 for(const batch of golden.batches)await appendEventsV1(store,golden.origin,batch as unknown as FleetEventV1[]);
 const files:Record<string,string>={};
 const walk=(directory:string):void=>{for(const entry of readdirSync(directory,{withFileTypes:true})){const path=join(directory,entry.name);if(entry.isDirectory())walk(path);else files[relative(store,path)]=readFileSync(path,"utf8");}};
 walk(store);
 expect(files).toEqual(golden.files);
});
