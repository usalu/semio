import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import fixture from "./🌐️remote-door.json" with {type:"json"};
import schema from "./🌐️remote-door.schema.json" with {type:"json"};
import {snapshotDoorV1,snapshotDoorRequestV1,snapshotRemoteOnlyRefusalV1} from "../🚪️door/🟦️.ts";
import {snapshotRunV1} from "../🟦️.ts";

test("remote-only source admission matches the independent SQLite vectors",()=>{
 const ajv=new Ajv({strict:false}); expect(ajv.validate({...schema,$schema:undefined},fixture)).toBe(true);
 const db=new Database(":memory:");try{const oracle=db.query(`with args as (select cast(key as integer) n,value v from json_each(?)), marker as (select coalesce(min(n),1000000) n from args where v='--'), flags as (select v from args,marker where args.n<marker.n and v like '--%'), paths as (select v from args,marker where v!='--' and (args.n>marker.n or v not like '-%')) select (? not in ('ok','unknown') and exists(select 1 from flags where v='--remote-only') and not exists(select 1 from flags where v in ('--dry-run','--affected')) and not exists(select 1 from flags where v not in ('--remote-only','--dry-run','--affected','--json','--bail')) and exists(select 1 from paths)) as refused`);for(const row of fixture.cases){const expected=!!(oracle.get(JSON.stringify(row.args),row.access) as {refused:number}).refused;expect(expected).toBe(row.refuse);expect(snapshotRemoteOnlyRefusalV1(row.args,row.access as never)).toBe(expected);}}finally{db.close();}
});

test("an unavailable remote-only source is refused before admission or capture",async()=>{
 let captured=false,admitted=false;const command=["test-file","--remote-only","--","a.rs"];
 const code=await snapshotDoorV1(process.cwd(),["repo",...command],command,{},undefined,{remoteStoreAccess:async()=>"missing",admit:async()=>{admitted=true;throw Error("admitted");},capture:async()=>{captured=true;throw Error("captured");}});
 expect(code).toBe(2);expect(admitted).toBe(false);expect(captured).toBe(false);
});

test("the real fleet store gate refuses a configured missing store before capture",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(),"semio-remote-door-"));try{mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:"g1-m15",groupId:"g1",storeRoot:join(root,"missing")}));let captured=false;const command=["test-file","--remote-only","--","a.rs"];const code=await snapshotDoorV1(root,["repo",...command],command,{},undefined,{admit:async()=>{throw Error("admitted");},capture:async()=>{captured=true;throw Error("captured");}});expect(code).toBe(2);expect(captured).toBe(false);}finally{rmSync(root,{recursive:true,force:true});}
});

test("dry-run and an unknown store continue through the ordinary source door",async()=>{
 for(const row of [{args:["--remote-only","--dry-run","a.rs"],access:"missing",probes:0,captures:0},{args:["--remote-only","a.rs"],access:"unknown",probes:1,captures:1}] as const){
  let probes=0,captured=0;const command=["test-file",...row.args];
  const code=await snapshotDoorV1(process.cwd(),["repo",...command],command,{},undefined,{remoteStoreAccess:async()=>{probes++;return row.access;},admit:async(_a,_e,body)=>body({}),wait:async()=>"healthy",capture:async()=>{captured++;return {kind:"inline"};}});
  expect(code).toBeUndefined();expect(probes).toBe(row.probes);expect(captured).toBe(row.captures);
 }
});

test("late missing journal store refuses before taking a snapshot lane",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(),"semio-remote-late-"));try{mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:"g1-m15",groupId:"g1",storeRoot:join(root,"missing")}));const base=join(root,"not-a-directory");writeFileSync(base,"protected");const command=["test-file","--remote-only","--","a.rs"];const request=snapshotDoorRequestV1(root,["repo",...command],command,{},"root","",root);await expect(snapshotRunV1(request,{base,heavyMembers:[],notice:()=>{}})).rejects.toThrow("shared fleet store");expect(readFileSync(base,"utf8")).toBe("protected");}finally{rmSync(root,{recursive:true,force:true});}
});

test("a store lost after preflight returns the source-door refusal before capture",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(),"semio-remote-race-"));try{mkdirSync(join(root,".cache","f"),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({originId:"g1-m15",groupId:"g1",storeRoot:join(root,"missing")}));const base=join(root,"not-a-directory");writeFileSync(base,"protected");const command=["test-file","--remote-only","--","a.rs"];const code=await snapshotDoorV1(root,["repo",...command],command,{},undefined,{remoteStoreAccess:async()=>"ok",admit:async(_a,_e,body)=>body({}),wait:async()=>"healthy",capture:(request,ports,limits)=>snapshotRunV1(request,{...ports,base,heavyMembers:[],notice:()=>{}},limits)});expect(code).toBe(2);expect(readFileSync(base,"utf8")).toBe("protected");}finally{rmSync(root,{recursive:true,force:true});}
});
