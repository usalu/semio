import {test,expect} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import vectors from "./previous-wal-vectors-dec13.json" with {type:"json"};
import {openReplicaV1,closeReplicaV1,checkpointReplicaV1,recallV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {readCheckpointV1,walHeaderV1,frameV1,payloadsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🟦️.ts";

test("previous checkpoint replays only the valid generation prefix",async()=>{
 const parent=new URL("./🗑️generated/",import.meta.url).pathname,db=new Database(":memory:");mkdirSync(parent,{recursive:true});
 try{for(const row of vectors.cases){const dir=mkdtempSync(join(parent,"previous-wal-")),worktree=join(dir,"tree"),storeRoot=join(dir,"store"),options={worktree,storeRoot,originId:"a1",groupId:"g1",lock:false,persistMilliseconds:0};mkdirSync(worktree,{recursive:true});mkdirSync(storeRoot,{recursive:true});
 try{let replica=await openReplicaV1(options);await checkpointReplicaV1(replica);await checkpointReplicaV1(replica);await closeReplicaV1(replica);const cache=join(worktree,".cache","f"),previous=join(cache,"state.ckp.prev"),checkpoint=await readCheckpointV1(previous,()=>undefined);if(!checkpoint)throw Error("previous checkpoint absent");const g=checkpoint.generation;
 const frame=(name:string)=>Buffer.from(frameV1([...payloadsV1([{kind:"memo",name,value:Buffer.from(name)}])][0]!));
 const prev=Buffer.concat([Buffer.from(walHeaderV1(g+row.previous)),frame("previous"),...(row.torn?[frame("torn").subarray(0,8)]:[])]),current=Buffer.concat([Buffer.from(walHeaderV1(g+row.current)),frame("current")]);writeFileSync(join(cache,"state.wal.prev"),prev);writeFileSync(join(cache,"state.wal"),current);const newest=join(cache,"state.ckp"),bad=readFileSync(newest);bad[bad.length-5]^=0xa5;writeFileSync(newest,bad);
 const expected=db.query("select name from (select 'previous' name,? offset,0 ordering union all select 'current',?,1) where offset in (0,1) and not (name='previous' and offset<>0) and not (name='current' and ?=1) order by ordering").all(row.previous,row.current,row.torn?1:0).map((x:any)=>x.name);expect(expected,row.name).toEqual(row.expected);replica=await openReplicaV1(options);try{const got=["previous","current"].filter(name=>recallV1(replica,name)!==undefined);expect(got,row.name).toEqual(expected);}finally{await closeReplicaV1(replica);}
 }finally{rmSync(dir,{recursive:true,force:true});}}
 }finally{db.close();}
},30000);
