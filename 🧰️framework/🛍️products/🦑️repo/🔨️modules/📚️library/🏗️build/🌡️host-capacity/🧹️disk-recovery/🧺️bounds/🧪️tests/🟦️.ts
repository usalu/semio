/** 🧪️ Tests for the bounded bytes of a bound entry: the concurrent walk counts what a plain synchronous walk counts, and a recent write ends it early. */
import {lstatSync,mkdirSync,mkdtempSync,readdirSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {boundedBytesV1} from "../🟦️.ts";

const root=mkdtempSync(join(tmpdir(),"bounded-bytes-")),old=new Date(Date.now()-30*86_400_000);
afterAll(()=>rmSync(root,{recursive:true,force:true}));

function oracle(path:string):{bytes:number;newestMs:number}{
 const info=lstatSync(path);let bytes=info.blocks*512,newestMs=info.mtimeMs;
 if(info.isDirectory())for(const name of readdirSync(path)){const inner=oracle(join(path,name));bytes+=inner.bytes;newestMs=Math.max(newestMs,inner.newestMs);}
 return{bytes,newestMs};
}

function tree(name:string,files:number):string{
 const base=join(root,name);
 for(let index=0;index<files;index++){const path=join(base,"d"+index%7,"s"+index%3,"f"+index);mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,Buffer.alloc(index%5*900,index));utimesSync(path,old,old);}
 const age=(directory:string):void=>{for(const name of readdirSync(directory)){const path=join(directory,name);if(lstatSync(path).isDirectory())age(path);}utimesSync(directory,old,old);};
 age(base);
 return base;
}

test("an old tree is counted whole like a synchronous walk counts it",async()=>{
 const base=tree("whole",300),walked=await boundedBytesV1(base,1_000_000,undefined,7*86_400_000),expected=oracle(base);
 expect(walked.complete).toBe(true);expect(walked.bytes).toBe(expected.bytes);expect(walked.newestMs).toBe(expected.newestMs);
});

test("a recent write ends the walk and proves the entry recent, and the entry limit ends it incomplete",async()=>{
 const base=tree("recent",300);writeFileSync(join(base,"d1","fresh"),"x");
 const early=await boundedBytesV1(base,1_000_000,undefined,60_000);
 expect(early.complete).toBe(false);expect(Date.now()-early.newestMs).toBeLessThan(60_000);
 const full=await boundedBytesV1(base,1_000_000);
 expect(full.complete).toBe(true);expect(full.bytes).toBeGreaterThanOrEqual(early.bytes);
 expect((await boundedBytesV1(base,20)).complete).toBe(false);
});

test("an absent path is an empty complete answer and a cancelled walk throws",async()=>{
 expect(await boundedBytesV1(join(root,"absent"),10)).toEqual({bytes:0,newestMs:0,complete:true});
 const controller=new AbortController();controller.abort();
 await expect(boundedBytesV1(tree("cancelled",20),1000,controller.signal)).rejects.toThrow();
});
