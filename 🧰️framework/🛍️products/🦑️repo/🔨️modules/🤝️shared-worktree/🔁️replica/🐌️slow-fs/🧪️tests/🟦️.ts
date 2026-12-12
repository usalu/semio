import {afterAll,expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,readdirSync,rmSync,symlinkSync,utimesSync,writeFileSync,type Stats} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {StatBudgetV1,isStatsV1} from "../🟦️.ts";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

const stampOf=(size:number):Stats=>({size,mtimeMs:size} as unknown as Stats);
const sizeOf=(path:string):number=>Number(path.split("/").pop());
const slowFilesystem=(milliseconds:number,calls:{count:number}={count:0})=>(path:string):Promise<Stats>=>{calls.count++;return new Promise(done=>setTimeout(()=>done(stampOf(sizeOf(path))),milliseconds));};

async function scan(budget:StatBudgetV1,paths:readonly string[],sliceMilliseconds:number,signal?:AbortSignal):Promise<number[]>{
 const sizes:number[]=[];
 for(let from=0;from<paths.length;){
  const upto=Math.min(paths.length,from+budget.chunk(sliceMilliseconds));
  for(const result of await budget.many(paths.slice(from,upto),signal))sizes.push(isStatsV1(result)?result.size:-1);
  from=upto;
 }
 return sizes;
}

test("heartbeats and incoming applies proceed during a scan of a filesystem whose every stat takes 40 ms",async()=>{
 const paths=Array.from({length:300},(_,index)=>`/slow/${index}`),budget=new StatBudgetV1({lstat:slowFilesystem(40),minimumChunk:16,maximumChunk:16});
 let beats=0,applied=0,last=performance.now(),widest=0,scanning=true;
 const beat=setInterval(()=>{const now=performance.now();widest=Math.max(widest,now-last);last=now;beats++;},5);
 const apply=(async()=>{while(scanning){await new Promise<void>(done=>setImmediate(done));applied++;}})();
 const started=performance.now(),sizes=await scan(budget,paths,6);
 scanning=false;await apply;clearInterval(beat);
 expect(sizes).toEqual(paths.map((_,index)=>index));
 expect(performance.now()-started).toBeGreaterThan(40);
 expect(beats).toBeGreaterThan(10);
 expect(applied).toBeGreaterThan(10);
 expect(widest).toBeLessThan(40);
});

test("the scan of a fixture tree equals the synchronous reference and a Python os.lstat oracle",async()=>{
 const root=mkdtempSync(join(tmpdir(),"slow-fs-"));scratch.push(root);
 const paths:string[]=[];
 for(let directory=0;directory<4;directory++){
  const folder=join(root,`d${directory}`);mkdirSync(folder);paths.push(folder);
  for(let file=0;file<30;file++){const path=join(folder,`f${file}`);writeFileSync(path,"x".repeat(directory*30+file));utimesSync(path,1_700_000_000+file,1_700_000_000+file);paths.push(path);}
 }
 symlinkSync("d0/f1",join(root,"link"));paths.push(join(root,"link"),join(root,"missing"));
 const budget=new StatBudgetV1({maximumChunk:16}),results=await budget.many(paths);
 const reference=(path:string)=>{try{const info=lstatSync(path);return [info.size,info.mtimeMs,info.mode,info.isDirectory()];}catch(error){return (error as NodeJS.ErrnoException).code;}};
 expect(results.map(result=>isStatsV1(result)?[result.size,result.mtimeMs,result.mode,result.isDirectory()]:result.code)).toEqual(paths.map(reference));
 expect(readdirSync(root).length).toBe(5);
 const oracle=spawnSync("python3",["-I","-c","import os,sys\nfor p in sys.argv[1:]:\n  try: print(os.lstat(p).st_size)\n  except OSError: print(-1)",...paths],{encoding:"utf8"}).stdout.trim().split("\n").map(Number);
 expect(results.map(result=>isStatsV1(result)?result.size:-1)).toEqual(oracle);
 expect((results.at(-1) as NodeJS.ErrnoException).code).toBe("ENOENT");
 expect(budget.mode().stated).toBe(paths.length);
});

test("an abort stops the scan between chunks and no further stat starts",async()=>{
 const calls={count:0},paths=Array.from({length:400},(_,index)=>`/slow/${index}`),budget=new StatBudgetV1({lstat:slowFilesystem(10,calls),minimumChunk:8,maximumChunk:8}),control=new AbortController();
 setTimeout(()=>control.abort(Error("shutdown")),35);
 await expect(budget.many(paths,control.signal)).rejects.toThrow("shutdown");
 const stopped=calls.count;
 await new Promise<void>(done=>setTimeout(done,60));
 expect(calls.count).toBe(stopped);
 expect(stopped).toBeLessThan(paths.length/2);
 await expect(budget.many(paths,control.signal)).rejects.toThrow("shutdown");
 expect(calls.count).toBe(stopped);
});

test("the chunk width follows the measured cost and the slice budget, within its bounds",async()=>{
 const budget=new StatBudgetV1({lstat:slowFilesystem(20),minimumChunk:4,maximumChunk:64});
 expect(budget.chunk(6)).toBe(64);
 await budget.many(Array.from({length:8},(_,index)=>`/slow/${index}`));
 expect(budget.chunk(6)).toBeLessThan(64);
 expect(budget.chunk(6)).toBeGreaterThanOrEqual(4);
});

test("the stat budget never calls a synchronous filesystem function",async()=>{
 const source=await Bun.file(new URL("../🟦️.ts",import.meta.url)).text();
 expect(source).not.toMatch(/\b\w+Sync\b/u);
});
