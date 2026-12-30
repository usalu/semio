/** 🗄️ Contract: a store with compressed targets answers every reader exactly like a plain one, takes far less room, and holds under a digest either nothing or the whole object, whenever its process dies. */
import {afterAll,expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createCasGuardV1} from "../../../../🚦️guard/🟦️.ts";
import {CAS_POLICY_V1} from "../../../../🧬️schema/🟦️.ts";
import {startRemoteCacheServerV1} from "../../../../../🌐️remote-cache/🖥️server/🟦️.ts";
import {createCasStoreV1} from "../../../🟦️.ts";
import {readCasObjectSyncV1,restoreCasObjectSyncV1} from "../../../🔁️sync/🟦️.ts";
import {CAS_COMPRESSED_POLICY_V1,createCompressedCasTargetsV1} from "../../🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(artifacts,{recursive:true});
const base=mkdtempSync(join(artifacts,"cas-compressed-store-")),mac=process.platform==="darwin",open:{close():Promise<void>}[]=[];
afterAll(async()=>{for(const targets of open)await targets.close();rmSync(base,{recursive:true,force:true});});
const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const text=(length:number,mark:string):Buffer=>Buffer.alloc(length,`${mark} _ZN5semio9framework5value17h0123456789abcdefE\0`);
async function filled(name:string,compress:boolean){
 const root=join(base,name),guard=createCasGuardV1({root,policy:CAS_POLICY_V1,partition:()=>undefined,usage:async()=>0}),targets=createCompressedCasTargetsV1({root});open.push(await targets);
 return createCasStoreV1({root,guard,...compress?{targets}:{}});
}

test("the switch is on, and one file in the making keeps at most half a megabyte for its pieces",()=>{
 const {enabled,pieceBytes,batchPieces,inFlightBatches}=CAS_COMPRESSED_POLICY_V1;
 expect(enabled).toBe(true);expect(pieceBytes*batchPieces*inFlightBatches).toBeLessThanOrEqual(2**19);
});

test("every reader of the store gets the same from compressed and from plain files",async()=>{
 const contents=[text(3000000,"a"),text(65536,"b"),text(100,"c"),Buffer.alloc(0)],plain=await filled("plain",false),packed=await filled("packed",true);
 for(const [index,content] of contents.entries()){
  const hash=sha(content),answers:unknown[]=[];
  for(const store of [plain,packed]){
   expect(await store.putChecked([content],{hash,size:content.length})).toMatchObject({outcome:"created",digest:{hash,size:content.length}});
   expect(await store.putChecked([content],{hash,size:content.length})).toMatchObject({outcome:"exists"});
   const target=join(base,`out-${index}-${store===plain?"p":"c"}`),link=target+"-link";
   answers.push([(await store.get(hash))!.size,(await store.open(hash))!.size,sha((await store.read(hash))!),await store.has([hash]),sha(readCasObjectSyncV1(store.root,hash)!),restoreCasObjectSyncV1(store.root,hash,target),sha(readFileSync(target)),await store.link(hash,link).then(()=>sha(readFileSync(link)))]);
  }
  expect(answers[1]).toEqual(answers[0]);
 }
 const room=(store:typeof plain):number=>statSync(store.objectPath(sha(contents[0]!))).blocks*512;
 if(mac)expect(room(packed)).toBeLessThan(room(plain)/5);
});

test("refused and broken uploads leave nothing, in both forms",async()=>{
 for(const compress of [false,true]){
  const store=await filled("refused"+compress,compress),content=text(500000,"x"),hash=sha(content);
  expect((await store.putChecked([text(500000,"y")],{hash,size:content.length})).outcome).toBe("digest-mismatch");
  expect((await store.putChecked([content.subarray(0,400000)],{hash,size:content.length})).outcome).toBe("length-mismatch");
  expect((await store.putChecked([content],{hash,size:content.length,maxBytes:100000})).outcome).toBe("too-large");
  expect((await store.putChecked((async function*(){yield content.subarray(0,300000);throw Error("gone");})(),{hash,size:content.length})).outcome).toBe("aborted");
  const stop=new AbortController();await expect(store.putChecked((async function*(){yield content.subarray(0,300000);stop.abort();yield content.subarray(300000);})(),{hash,size:content.length},stop.signal)).rejects.toThrow();
  expect([compress,readdirSync(join(store.root,"v1","t")),existsSync(store.objectPath(hash))]).toEqual([compress,[],false]);
  expect((await store.putChecked([content],{hash,size:content.length})).outcome).toBe("created");
 }
});

test("a cache server answers the bytes, the length and parts of a compressed object",async()=>{
 const store=await filled("server",true),server=await startRemoteCacheServerV1({directory:join(base,"cache"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"main",tokens:{write:"t"},validation:"off",hostStore:store});
 try{
  const content=text(2500000,"s"),hash=sha(content),url=`${server.url}/main/cas/${hash}`,headers={authorization:"Bearer t"};
  expect((await fetch(url,{method:"PUT",headers,body:new Uint8Array(content)})).status).toBe(200);
  expect((await fetch(url,{method:"HEAD",headers})).headers.get("content-length")).toBe(String(content.length));
  expect(sha(new Uint8Array(await (await fetch(url,{headers})).arrayBuffer()))).toBe(hash);
  if(mac)expect(statSync(store.objectPath(hash)).blocks*512).toBeLessThan(content.length/5);
 }finally{await server.stop();}
},30000);

test("a process killed at any moment leaves only whole objects under their digests",async()=>{
 const root=join(base,"killed");let seen=0,cut=0;
 for(let round=0;round<12;round++){
  const child=spawn(process.execPath,[join(import.meta.dir,"🔪️writer.ts"),root,"round"+round],{stdio:["ignore","pipe","pipe"]});let ended=0,errors="";
  child.stderr.on("data",chunk=>{errors+=chunk;});
  await new Promise<void>(accept=>{child.stdout.on("data",chunk=>{const before=ended;ended+=String(chunk).split("\n").length-1;if(before===0&&ended>0)setTimeout(()=>child.kill("SIGKILL"),round*7);});child.on("close",()=>accept());});
  expect(errors).toBe("");seen+=ended;cut+=readdirSync(join(root,"v1","t")).length>0?1:0;
  for(const shard of readdirSync(join(root,"v1","o")))for(const name of readdirSync(join(root,"v1","o",shard)))expect(sha(readFileSync(join(root,"v1","o",shard,name)))).toBe(shard+name);
 }
 expect(seen).toBeGreaterThanOrEqual(12);expect(cut,"some of the kills fell into a write").toBeGreaterThan(0);
 if(mac)expect(spawnSync("/bin/sh",["-c",`find "$0" -type f -flags +compressed | wc -l`,join(root,"v1","o")],{encoding:"utf8"}).stdout.trim()).not.toBe("0");
},120000);
