import {afterEach,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {PassThrough,Writable} from "node:stream";
import {meshAdoptLeaseV1,meshAdoptStdinV1,meshAdoptStreamV1,meshAdoptV1,meshPolicyV1} from "../🟨️.mjs";
import {pruneStoreCodeV1,readCodeLeasesV1,storeCodeDirectoryV1} from "../../../../🛡️resilience/🟦️.ts";
import resilience from "../../../../🛡️resilience/🧬️schema/🔣️.json";

const scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-lease-"));scratch.push(path);return path;};
const sha=(data:string)=>createHash("sha256").update(data).digest("hex");
const seal=(store:string,files:Record<string,string>,createdMs:number)=>{
 const rows=Object.entries(files).map(([path,data])=>({path,sha256:sha(data),bytes:data.length,executable:false})),digest=sha(JSON.stringify(rows)+createdMs),root=join(store,"v1","bootstrap","code",digest);
 for(const [path,data] of Object.entries(files)){mkdirSync(join(root,"files",...path.split("/").slice(0,-1)),{recursive:true});writeFileSync(join(root,"files",...path.split("/")),data);}
 writeFileSync(join(root,"sealed.json"),JSON.stringify({version:1,digest,createdMs,moduleRoot:"mod",files:rows}));
 return digest;
};

test("the lease policy of the gate is the one of the resilience schema",()=>{
 const policy=resilience.definitions.CodeLeasePolicy.const;
 expect(meshPolicyV1.adoptLease).toEqual({prefix:policy.prefix,ttlMilliseconds:policy.ttlMilliseconds,refreshMilliseconds:policy.refreshMilliseconds});
});

test("a snapshot that is streamed to a slow peer is not pruned under it, and is pruned again once the stream ended",async()=>{
 const store=temporary(),files={"mod/a.txt":"a".repeat(200_000),"mod/b.txt":"b".repeat(200_000),"mod/c.txt":"c".repeat(200_000)};
 const target=seal(store,files,1000),newer=[2000,3000,4000].map(at=>seal(store,{"mod/x.txt":String(at)},at));
 const received:Buffer[]=[];
 const slow=new Writable({highWaterMark:1024,write(chunk,_encoding,done){received.push(chunk);setTimeout(done,5);}});
 const ended=new Promise(done=>slow.on("finish",done));
 meshAdoptStdinV1(store,target)(slow as never);
 expect([...(await readCodeLeasesV1(store)).keys()],"the lease names the streamed snapshot").toEqual([target]);
 expect(await pruneStoreCodeV1(store,1,new Set(),Date.now()),"the pruner keeps the leased snapshot and removes the other old ones").toEqual(newer.slice(0,2).reverse());
 expect(existsSync(join(storeCodeDirectoryV1(store),target,"files","mod","c.txt"))).toBe(true);
 await ended;
 const text=Buffer.concat(received).toString("latin1");
 expect(text.endsWith(`E ${target}\n`)).toBe(true);
 expect(readdirSync(storeCodeDirectoryV1(store)).filter(name=>name.startsWith(".lease-")),"the lease is released at the end").toEqual([]);
 expect(await pruneStoreCodeV1(store,1,new Set(),Date.now())).toEqual([target]);
});

test("a lease that expired, claims too much or is torn pins nothing, and the pruner removes the old lease file",async()=>{
 const store=temporary(),old=seal(store,{"mod/a.txt":"a"},1000),keep=seal(store,{"mod/a.txt":"b"},2000),base=storeCodeDirectoryV1(store),now=1_800_000_000_000;
 const lease=(name:string,body:string)=>writeFileSync(join(base,name),body);
 lease(`.lease-${old}-expired.json`,JSON.stringify({version:1,digest:old,holder:"x",expiresMs:now-1}));
 expect((await readCodeLeasesV1(store,now)).size).toBe(0);
 lease(`.lease-${old}-forever.json`,JSON.stringify({version:1,digest:old,holder:"x",expiresMs:now+meshPolicyV1.adoptLease.ttlMilliseconds*1000}));
 lease(`.lease-${old}-torn.json`,"{");
 expect((await readCodeLeasesV1(store,now)).size).toBe(0);
 expect(await pruneStoreCodeV1(store,1,new Set(),now)).toEqual([old]);
 expect(keep).toBeTruthy();
 const clock=meshAdoptLeaseV1(store,keep,()=>now);
 expect([...(await readCodeLeasesV1(store,now)).keys()]).toEqual([keep]);
 clock.release();
 expect((await readCodeLeasesV1(store,now)).size).toBe(0);
});

test("a snapshot that lost a file is refused before the first byte, and a file that vanishes mid stream ends the stream with its name",async()=>{
 const store=temporary(),digest=seal(store,{"mod/a.txt":"a","mod/b.txt":"b"},1000),root=join(store,"v1","bootstrap","code",digest);
 const chunks=meshAdoptStreamV1(root),first=[chunks.next().value,chunks.next().value];
 expect(first.length).toBe(2);
 rmSync(join(root,"files","mod","b.txt"));
 const rest=[...chunks].map(chunk=>chunk.toString("latin1")).join("");
 expect(rest).not.toContain("E ");
 expect(rest).toContain(`X ${Buffer.from("mod/b.txt").toString("base64url")}`);
 expect(()=>[...meshAdoptStreamV1(root)]).toThrow("snapshot incomplete");
 expect(()=>meshAdoptStdinV1(store,digest)).toThrow("snapshot incomplete");
 expect(readdirSync(storeCodeDirectoryV1(store)).filter(name=>name.startsWith(".lease-")),"a refused stream leaves no lease").toEqual([]);
 const entry=temporary(),previous={...process.env};process.env.SEMIO_FLEET_ENTRY_DIR=entry;
 try{
  const sink=new PassThrough(),data:Buffer[]=[];sink.on("data",chunk=>data.push(chunk));
  const lost=Buffer.concat([Buffer.from(`X ${Buffer.from("mod/b.txt").toString("base64url")}\n`)]);
  await expect(meshAdoptV1(digest,(async function*(){yield lost;})(),"macos",()=>({}))).rejects.toThrow("the sender lost a file");
 }finally{for(const key of Object.keys(process.env))if(!(key in previous))delete process.env[key];Object.assign(process.env,previous);}
});
