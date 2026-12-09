import {afterAll,expect,mock,test} from "bun:test";
import {createHash} from "node:crypto";
import * as namespace from "node:fs/promises";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const real={...namespace};
let delay=0;
mock.module("node:fs/promises",()=>({...real,readFile:async(...parameters:Parameters<typeof real.readFile>)=>{if(delay>0)await new Promise<void>(done=>setTimeout(done,delay));return real.readFile(...parameters);}}));
const {intactSnapshotV1,snapshotsOfV1}=await import("../🛟️supervisor/🟦️.ts");

const sealed=(files:number,damaged=false):string=>{
 const directory=mkdtempSync(join(tmpdir(),"boot-async-"));scratch.push(directory);
 mkdirSync(join(directory,"files"));
 const list=Array.from({length:files},(_,index)=>{const body=`file ${index}\n`;writeFileSync(join(directory,"files",`f${index}`),damaged&&index===files-1?"changed\n":body);return {path:`f${index}`,bytes:body.length,sha256:createHash("sha256").update(body).digest("hex")};});
 writeFileSync(join(directory,"sealed.json"),JSON.stringify({digest:"d",createdMs:1,files:list}));
 return directory;
};

test("hashing a sealed snapshot on a slow filesystem keeps the loop beating",async()=>{
 const directory=sealed(40);delay=25;
 let beats=0,last=performance.now(),widest=0;
 const beat=setInterval(()=>{const now=performance.now();widest=Math.max(widest,now-last);last=now;beats++;},5);
 const started=performance.now(),seal=await intactSnapshotV1(directory);
 clearInterval(beat);delay=0;
 expect(seal?.files.length).toBe(40);
 expect(performance.now()-started).toBeGreaterThan(500);
 expect(beats).toBeGreaterThan(40);
 expect(widest).toBeLessThan(60);
});

test("intact equals the synchronous reference: sound and damaged snapshots",async()=>{
 expect((await intactSnapshotV1(sealed(5)))?.files.length).toBe(5);
 expect(await intactSnapshotV1(sealed(5,true))).toBeUndefined();
 expect(await intactSnapshotV1(join(tmpdir(),"no-such-snapshot"))).toBeUndefined();
});

test("an abort stops hashing between files",async()=>{
 const directory=sealed(40);delay=20;
 const control=new AbortController();
 setTimeout(()=>control.abort(Error("shutdown")),50);
 const started=performance.now(),seal=await intactSnapshotV1(directory,control.signal);
 delay=0;
 expect(seal).toBeUndefined();
 expect(performance.now()-started).toBeLessThan(400);
 expect(await intactSnapshotV1(directory,control.signal)).toBeUndefined();
 expect((await intactSnapshotV1(directory))?.files.length).toBe(40);
});

test("snapshots are listed newest first, refused and foreign entries left out, and an abort ends the listing",async()=>{
 const root=mkdtempSync(join(tmpdir(),"boot-async-root-"));scratch.push(root);
 const code=join(root,".cache","f","code");
 for(const [name,created] of [["a",1],["b",3],["c",2]] as const){const digest=name.repeat(64);mkdirSync(join(code,digest),{recursive:true});writeFileSync(join(code,digest,"sealed.json"),JSON.stringify({createdMs:created}));}
 mkdirSync(join(code,"not-a-digest"));
 writeFileSync(join(code,"history.json"),JSON.stringify({version:1,runs:[],refused:["c".repeat(64)]}));
 expect((await snapshotsOfV1(root)).map(item=>item.digest[0])).toEqual(["b","a"]);
 const control=new AbortController();control.abort();
 expect(await snapshotsOfV1(root,control.signal)).toEqual([]);
});
