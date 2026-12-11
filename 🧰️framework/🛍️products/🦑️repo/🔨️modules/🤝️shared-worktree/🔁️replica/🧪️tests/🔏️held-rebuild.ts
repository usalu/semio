/** 🔏️ Contract: a fold of the whole store (a join, the rebuild of a missing or corrupt state) judges the puts of an origin the publish gate holds against the heads of the other origins: a held origin's base-less stale tree never wins, a genuine put on the head does.
 * @see ../../🎣️tiers/🧬️schema/🔣️.json `PublishFloorPolicy` */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PUBLISH_FLOOR_POLICY_V1} from "../../🎣️tiers/🟦️.ts";
import {appendEventsV1,formatHlcV1,writeBlobV1} from "../../📒️journal/🟦️.ts";
import {closeReplicaV1,followOnceV1,joinV1,openReplicaV1,type ReplicaOptionsV1} from "../🟦️.ts";

const scratch:string[]=[],temp=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`replica-held-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),path="🎣️tiers/notes.txt";

async function world(){
 const store=temp("store"),source=temp("blobs"),now=Date.now();
 const attest=(origin:string,body:Record<string,unknown>):void=>{const directory=join(store,"v1","origins",origin);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"attest.json"),JSON.stringify({originId:origin,...body}));};
 const put=async(origin:string,text:string,offset:number,base:string|null):Promise<void>=>{const file=join(source,sha(text));writeFileSync(file,text);await writeBlobV1(store,origin,sha(text),file);await appendEventsV1(store,origin,[{version:1,hlc:formatHlcV1({ms:now+offset,counter:0},origin),operation:"put",path,sha256:sha(text),bytes:text.length,executable:false,base}]);};
 const options=(worktree:string):ReplicaOptionsV1=>({worktree,storeRoot:store,originId:"b",groupId:"g1",moduleHold:{enabled:false},pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60_000});
 attest("good",{publishCode:PUBLISH_FLOOR_POLICY_V1.minimumPublishCode});attest("aa-old",{});
 await put("good","one\n",-9000,null);await put("good","two\n",-8000,sha("one\n"));
 await put("aa-old","one\n",-1000,null);
 return {store,put,options};
}

test("a join does not let a held origin's base-less stale tree win over the head",async()=>{
 const {put,options}=await world(),tree=temp("join");
 await joinV1(options(tree));
 expect(readFileSync(join(tree,path),"utf8")).toBe("two\n");
 await put("good","three\n",0,sha("two\n"));
 const replica=await openReplicaV1(options(tree));
 try{await followOnceV1(replica);expect(readFileSync(join(tree,path),"utf8")).toBe("three\n");}finally{await closeReplicaV1(replica);}
},120_000);

test("the rebuild of a corrupt state does not let a held origin's base-less stale tree win over the head",async()=>{
 const {options}=await world(),tree=temp("rebuild");
 await joinV1(options(tree));
 const state=join(tree,".cache","f");
 for(const name of ["state.json","state.bin"])try{writeFileSync(join(state,name),"{torn");}catch{}
 const replica=await openReplicaV1(options(tree));
 try{await followOnceV1(replica);expect(replica.manifest.shaAt(replica.book.find(path)!)).toBe(sha("two\n"));expect(readFileSync(join(tree,path),"utf8")).toBe("two\n");}finally{await closeReplicaV1(replica);}
},120_000);
