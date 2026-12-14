import {afterEach,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {showMeshLoginsV1} from "../⌨️command/🟦️.ts";
import texts from "../📖️texts/🔣️.json";

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});

const store=(rows:Record<string,unknown>)=>{
 const root=mkdtempSync(join(tmpdir(),"semio-logins-"));scratch.push(root);
 for(const [origin,probes] of Object.entries(rows)){mkdirSync(join(root,"v1","origins",origin),{recursive:true});writeFileSync(join(root,"v1","origins",origin,"mesh.json"),JSON.stringify({version:1,originId:origin,wallMs:1,probes}));}
 return root;
};
const capture=()=>{const lines:{key:string;variables:Record<string,unknown>}[]=[];return{lines,say:(key:string,variables:Record<string,unknown>={})=>{lines.push({key,variables});}};};

test("fleet status tells one table of the logins every machine probed: the counts, then each pair that cannot log in with its reason, its age and its address",async()=>{
 const now=10_000_000;
 const root=store({
  "g1-server":{"g1-m01":{atMs:now-60_000,ok:true,reason:"login"},"g1-m05":{atMs:now-120_000,ok:false,reason:"refused",address:"192.168.178.65"},"g1-m17":{atMs:now-30_000,ok:true,reason:"login"}},
  "g1-m01":{"g1-server":{atMs:now-90_000,ok:true,reason:"login"},"g1-m05":{atMs:now-200_000,ok:false,reason:"timeout"}},
  "g1-m02":{},
 });
 const {lines,say}=capture();
 await showMeshLoginsV1(root,say as never,now);
 expect(lines[0]).toEqual({key:"fleet.mesh.header",variables:{ok:3,total:5,observers:2,age:30}});
 expect(lines.slice(1)).toEqual([
  {key:"fleet.mesh.row",variables:{from:"g1-m01",to:"g1-m05",reason:"@fleet.mesh.reason.timeout",age:"200s",address:"-"}},
  {key:"fleet.mesh.row",variables:{from:"g1-server",to:"g1-m05",reason:"@fleet.mesh.reason.refused",age:"120s",address:"192.168.178.65"}},
 ]);
 const none=capture();
 await showMeshLoginsV1(store({"g1-m01":{}}),none.say as never,now);
 expect(none.lines).toEqual([{key:"fleet.mesh.none",variables:{}}]);
 const missing=capture();
 await showMeshLoginsV1(join(tmpdir(),"semio-no-store-here"),missing.say as never,now);
 expect(missing.lines).toEqual([{key:"fleet.mesh.none",variables:{}}]);
});

test("every text of the login table exists in English and German",()=>{
 const keys=["fleet.mesh.header","fleet.mesh.row","fleet.mesh.none",...["refused","timeout","no-route","denied","host-key","no-ssh","no-address","error"].map(reason=>`fleet.mesh.reason.${reason}`)];
 for(const key of keys){const row=(texts.messages as Record<string,{en?:string;de?:string}>)[key];expect(row?.en?.length).toBeGreaterThan(5);expect(row?.de?.length).toBeGreaterThan(5);expect(row!.en).not.toBe(row!.de);}
});
