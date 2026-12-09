/** 🪞️ Contract: `repo land` runs from a sealed implementation image whose loader answers `readFileSync` of every file of the image with the captured bytes, so every read of the live tree by the landing (base check, three-way rebase, read-back, rollback point) goes through raw descriptor reads and sees the live bytes of a file that is part of the image.
 * @see ../../🟦️.ts
 * @see ../../🧭️flow/🟦️.ts */
import {expect,mock,test} from "bun:test";
import {createHash} from "node:crypto";
import * as fs from "node:fs";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const real={...fs},originalRead=fs.readFileSync,captured=new Map<string,string>();
mock.module("node:fs",()=>({...real,default:{...real},readFileSync:(name:unknown,options?:BufferEncoding|{encoding?:BufferEncoding})=>{
 const bytes=captured.get(resolve(String(name)));
 if(bytes===undefined)return originalRead(name as string,options as BufferEncoding);
 return options===undefined?Buffer.from(bytes):Buffer.from(bytes).toString(typeof options==="string"?options:options.encoding);
}}));
const land=await import("../../🟦️.ts");
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-sealed-"));captured.clear();try{await run(directory);}finally{captured.clear();rmSync(directory,{recursive:true,force:true});}};
const put=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const entry=(path:string,base:string|null,after:string|null)=>({path,op:"write" as const,base,after,area:"x"});
const stage={version:1 as const,id:"s",lane:"T1",title:"Sealed",bases:{},deletes:[]};
const decoder=new TextDecoder();

test("the stub answers a captured file with the captured bytes, so the guards below prove the landing does not use readFileSync", scratch(directory=>{
 put(directory,"lib/a.ts","live");captured.set(join(directory,"lib/a.ts"),"captured");
 expect(fs.readFileSync(join(directory,"lib/a.ts"),"utf8")).toBe("captured");
 expect(land.landHashV1(land.landReadLiveBytesV1(join(directory,"lib/a.ts"))!)).toBe(sha("live"));
}));

test("the stale-base check hashes the live bytes of a file of the image, not the captured ones", scratch(directory=>{
 put(directory,"lib/a.ts","live");captured.set(join(directory,"lib/a.ts"),"captured");
 const changeset=Object.freeze({stage,entries:[entry("lib/a.ts",sha("live"),sha("next"))],bytes:new Map([["lib/a.ts",new TextEncoder().encode("next")]])});
 expect(land.landBaseProblemsV1(directory,changeset)).toEqual([]);
}));

test("the three-way rebase merges onto the live bytes of a file of the image and keeps a key the image lacks", scratch(directory=>{
 const base="a\nb\nc\nd\ne\nf\ng\nh\n",staged="a\nb\nc\nd\ne\nf\ng\nH\n",live="A\nb\nc\nd\ne\nf\ng\nh\n";
 put(directory,"lib/a.ts",live);captured.set(join(directory,"lib/a.ts"),base);put(join(directory,"stage"),`base/${sha(base)}`,base);
 const changeset=Object.freeze({stage,entries:[entry("lib/a.ts",sha(base),sha(staged))],bytes:new Map([["lib/a.ts",new TextEncoder().encode(staged)]])});
 const problems=land.landBaseProblemsV1(directory,changeset);
 expect(problems.map(row=>row.kind)).toEqual(["stale"]);
 const rebased=land.landRebaseV1(directory,join(directory,"stage"),changeset,problems);
 expect(rebased.merged).toEqual(["lib/a.ts"]);expect(decoder.decode(rebased.changeset.bytes.get("lib/a.ts"))).toBe("A\nb\nc\nd\ne\nf\ng\nH\n");
}));

test("the read-back of a landed file of the image sees the landed bytes", scratch(directory=>{
 put(directory,"lib/a.ts","landed");captured.set(join(directory,"lib/a.ts"),"captured");
 const changeset=Object.freeze({stage,entries:[entry("lib/a.ts",sha("captured"),sha("landed"))],bytes:new Map([["lib/a.ts",new TextEncoder().encode("landed")]])});
 expect(land.landVerifyAppliedV1(directory,changeset,{sleep:()=>{}})).toEqual([]);
}));

test("the live read names an absent file and a directory as typed absence, never as image bytes", scratch(directory=>{
 expect(land.landReadLiveBytesV1(join(directory,"nothing"))).toBeNull();
 put(directory,"lib/a.ts","x");
 expect(()=>land.landReadLiveBytesV1(join(directory,"lib"))).toThrow();
}));
