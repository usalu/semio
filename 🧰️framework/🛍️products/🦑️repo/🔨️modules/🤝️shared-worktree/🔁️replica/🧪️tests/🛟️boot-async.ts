import {afterAll,expect,mock,test} from "bun:test";
import {createHash} from "node:crypto";
import * as namespace from "node:fs/promises";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const real={...namespace};
let delay=0,reads=0,onRead:(count:number)=>void=()=>{};
mock.module("node:fs/promises",()=>({...real,readFile:async(...parameters:Parameters<typeof real.readFile>)=>{reads++;onRead(reads);if(delay>0)await new Promise<void>(done=>setTimeout(done,delay));return real.readFile(...parameters);}}));
const {intactSnapshotV1,snapshotsOfV1}=await import("../🛟️supervisor/🟦️.ts");

const sealReads=1;
const sealed=(files:number,damaged=false):string=>{
 const directory=mkdtempSync(join(tmpdir(),"boot-async-"));scratch.push(directory);
 mkdirSync(join(directory,"files"));
 const list=Array.from({length:files},(_,index)=>{const body=`file ${index}\n`;writeFileSync(join(directory,"files",`f${index}`),damaged&&index===files-1?"changed\n":body);return {path:`f${index}`,bytes:body.length,sha256:createHash("sha256").update(body).digest("hex")};});
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({digest:"d",createdMs:1,files:list}));
 return directory;
};

test("hashing a sealed snapshot on a slow filesystem hands the loop a turn between any two files",async()=>{
 const directory=sealed(40);delay=25;reads=0;
 let turns=0,widest=0,seen=0,hashing=true;
 const loop=(async()=>{while(hashing){await new Promise<void>(done=>setImmediate(done));widest=Math.max(widest,reads-seen);seen=reads;turns++;}})();
 const seal=await intactSnapshotV1(directory);
 hashing=false;await loop;delay=0;
 expect(seal?.files.length).toBe(40);
 expect(reads,"one read of the seal and one per sealed file").toBe(sealReads+seal!.files.length);
 expect(turns).toBeGreaterThanOrEqual(seal!.files.length);
 expect(widest).toBeLessThanOrEqual(1);
});

test("intact equals the synchronous reference: sound and damaged snapshots",async()=>{
 expect((await intactSnapshotV1(sealed(5)))?.files.length).toBe(5);
 expect(await intactSnapshotV1(sealed(5,true))).toBeUndefined();
 expect(await intactSnapshotV1(join(tmpdir(),"no-such-snapshot"))).toBeUndefined();
});

test("an abort stops hashing between files",async()=>{
 const directory=sealed(40);delay=20;reads=0;
 const control=new AbortController();
 onRead=count=>{if(count===3)control.abort(Error("shutdown"));};
 const seal=await intactSnapshotV1(directory,control.signal);
 delay=0;onRead=()=>{};
 expect(seal).toBeUndefined();
 expect(reads,"hashing stopped within the files that were already in flight").toBeLessThanOrEqual(4);
 expect(await intactSnapshotV1(directory,control.signal)).toBeUndefined();
 expect((await intactSnapshotV1(directory))?.files.length).toBe(40);
});

test("snapshots are listed newest first, refused and foreign entries left out, and an abort ends the listing",async()=>{
 const root=mkdtempSync(join(tmpdir(),"boot-async-root-"));scratch.push(root);
 const code=join(root,".cache","f","k");
 for(const [name,created] of [["a",1],["b",3],["c",2]] as const){const digest=name.repeat(64);mkdirSync(join(code,digest.slice(0,12)),{recursive:true});writeFileSync(join(code,digest.slice(0,12),"sealed.json"),JSON.stringify({digest,createdMs:created}));}
 mkdirSync(join(code,"not-a-digest"));
 writeFileSync(join(code,"history.json"),JSON.stringify({version:1,runs:[],refused:["c".repeat(64)]}));
 expect((await snapshotsOfV1(root)).map(item=>item.digest[0])).toEqual(["b","a"]);
 const control=new AbortController();control.abort();
 expect(await snapshotsOfV1(root,control.signal)).toEqual([]);
});
