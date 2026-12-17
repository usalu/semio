/** 🧷️ Contract of the partition image self-heal: a born but detached or deleted image is birthed and mounted before anything writes below its mountpoint, an attached one costs nothing.
 * @see ../../🟦️.ts */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {ensureCachePartitionImageV1,imageAttachedAtV1} from "../../🟦️.ts";

let base="";
beforeAll(()=>{base=mkdtempSync(join(tmpdir(),"ensure-image-"));});
afterAll(()=>{rmSync(base,{recursive:true,force:true});});

const control=undefined as never;
const ports=(platform:string,mounted:boolean,log:string[])=>({platform,mounted:()=>mounted,open:async()=>{log.push("open");return{close:()=>{log.push("close");}};}});

test("a detached image is opened and closed again, the mount stays",async()=>{
 const log:string[]=[];
 expect(await ensureCachePartitionImageV1("/workspace","rust",control,ports("darwin",false,log))).toBe(true);
 expect(log).toEqual(["open","close"]);
});

test("an attached image costs nothing and a platform without images is never touched",async()=>{
 const log:string[]=[];
 expect(await ensureCachePartitionImageV1("/workspace","rust",control,ports("darwin",true,log))).toBe(false);
 expect(await ensureCachePartitionImageV1("/workspace","rust",control,ports("linux",false,log))).toBe(false);
 expect(log).toEqual([]);
});

test("a bare mountpoint on the device of its partition directory is not attached, and a missing one is not either",()=>{
 const directory=mkdtempSync(join(base,"p-"));
 expect(imageAttachedAtV1(directory)).toBe(false);
 mkdirSync(join(directory,"m"));writeFileSync(join(directory,"image.json"),"{}");
 expect(imageAttachedAtV1(directory)).toBe(false);
});
