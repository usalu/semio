/** 🧯️ Pins that a failed owner task is surfaced in both languages and that its live descendants are cancelled. */
import {test,expect} from "bun:test";
import {spawn} from "node:child_process";
import {executeOwnerArgumentsV1} from "../../🟨️.mjs";
import {readProcessTableV1,descendantsOfV1} from "../🟨️.mjs";
import {BOOTSTRAP_TEXTS_V1} from "../../../../📖️texts/🟦️.ts";

const context={root:process.cwd(),projectName:"owner",targetName:"probe",projectsConfigurations:{projects:{owner:{root:"."}}}};
const run=async(delegate:(plan:any,context:any)=>Promise<any>)=>{
 const lines:string[]=[],original=process.stderr.write.bind(process.stderr);(process.stderr as any).write=(chunk:any)=>{lines.push(String(chunk));return true;};
 let thrown:unknown;try{await executeOwnerArgumentsV1({command:"repo x",forwardAllArgs:false},context,delegate);}catch(error){thrown=error;}finally{(process.stderr as any).write=original;}
 return {text:lines.join(""),thrown};
};

test("a failed delegate prints task and exit status",async()=>{
 const {text}=await run(async()=>({success:false,code:2}));
 expect(text).toContain("owner:probe");expect(text).toContain("2");
});

test("a thrown delegate prints the error with its cause and still throws",async()=>{
 const {text,thrown}=await run(async()=>{throw new Error("outer",{cause:new Error("inner-cause")});});
 expect(text).toContain("outer");expect(text).toContain("inner-cause");expect((thrown as Error).message).toBe("outer");
});

test("a descendant that outlives the failed task is reported and cancelled",async()=>{
 let pid=0;
 const {text}=await run(async()=>{const child=spawn(process.execPath,["-e","setInterval(()=>{},1000)"],{stdio:"ignore",detached:true});pid=child.pid!;child.unref();await new Promise(accept=>setTimeout(accept,2500));return {success:false,code:1};});
 expect(text).toContain(String(pid));
 await new Promise(accept=>setTimeout(accept,300));
 expect(()=>process.kill(pid,0)).toThrow();
},20000);

test("the descendant walk follows parent links transitively and the texts exist in en and de",()=>{
 expect([...descendantsOfV1(1,[[2,1],[3,2],[4,9]])].sort()).toEqual([2,3]);
 expect(readProcessTableV1().some(([pid])=>pid===process.pid)).toBe(true);
 for(const key of ["owner-task-failed","owner-task-threw","owner-task-orphans","owner-task-orphans-left"])for(const language of ["en","de"])expect((BOOTSTRAP_TEXTS_V1.catalog.messages as Record<string,Record<string,string>>)["nx."+key]![language]!.length).toBeGreaterThan(0);
});
