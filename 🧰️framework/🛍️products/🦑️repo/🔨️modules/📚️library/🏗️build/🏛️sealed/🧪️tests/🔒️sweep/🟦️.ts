import{test,expect}from"bun:test";
import{spawn}from"node:child_process";
import{once}from"node:events";
import{existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import Ajv from"ajv";
import{testPythonV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from"./🔣️.json" with{type:"json"};
import schema from"./🧬️.json" with{type:"json"};
import{sealedEntryOfV1,sealedPolicyV1}from"../../🟦️.ts";
import{collectSealedStoreV1}from"../../📤️promotion/🟦️.ts";

test("global sweep skips a separately locked publisher and unknown owners, then collects after release",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const root=mkdtempSync(join(tmpdir(),"sealed-sweep-")),policy={...sealedPolicyV1,maximumBytes:1,quietMilliseconds:0,keepPrevious:0};
 const digest=(c:string)=>c.repeat(64),make=(id:string,valid:boolean)=>{const entry=sealedEntryOfV1(root,id,policy);mkdirSync(entry.directory,{recursive:true});writeFileSync(entry.lock,"");const pointer={version:1 as const,entry:id,digest:digest("a"),loader:digest("b"),bytes:1,files:1,promotedAtMs:1,previous:[]};writeFileSync(entry.pointer,valid?JSON.stringify(pointer):"{}");writeFileSync(entry.snapshot(pointer.digest),"current");writeFileSync(entry.snapshot(digest("c")),"candidate");return{entry,pointer,candidate:entry.snapshot(digest("c"))};};
 const own=make("owner",true),peers=Object.fromEntries(fixture.cases.map(row=>[row.id,make(row.id,row.valid)]));
 writeFileSync(join(peers.staged!.entry.directory,digest("c")+"."+process.pid+".stage.json"),JSON.stringify({version:1,digest:digest("c"),loader:digest("b"),basedOn:digest("a"),pid:process.pid,atMs:Date.now()}));
 const python=testPythonV1();if(!python)throw Error("Python SQLite oracle required");
 const child=spawn(python,["-u","-c","import sqlite3,sys; c=sqlite3.connect(sys.argv[1],timeout=0); c.execute(\"BEGIN EXCLUSIVE\"); print(\"locked\",flush=True); sys.stdin.readline(); c.rollback(); c.close()",peers.busy!.entry.lock],{stdio:["pipe","pipe","pipe"]});
 try{const [ready]=await once(child.stdout!,"data");expect(String(ready).trim()).toBe("locked");const run=()=>collectSealedStoreV1(root,own.entry,own.pointer,Date.now(),policy);run();for(const row of fixture.cases)expect(existsSync(peers[row.id]!.candidate),row.id).toBe(row.afterFirst);const ended=once(child,"exit");child.stdin!.end("release\n");await ended;run();for(const row of fixture.cases)expect(existsSync(peers[row.id]!.candidate),row.id).toBe(row.afterRelease);}
 finally{if(child.exitCode===null)child.kill();rmSync(root,{recursive:true,force:true});}
});
