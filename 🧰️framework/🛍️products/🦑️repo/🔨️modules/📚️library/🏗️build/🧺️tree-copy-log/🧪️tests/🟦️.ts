import {expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {TREE_COPY_POLICY_V1} from "../../../../../../../🔨️modules/📁️filesystem/🐜️tree-copy/🟦️.ts";
import {treeCopyTraceV1} from "../🟦️.ts";

const rows=(directory:string):{event:string;source:string}[]=>readFileSync(join(directory,"exit.log"),"utf8").split("\n").filter(Boolean).map(line=>JSON.parse(line));
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"tree-copy-log-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("the log keeps the newest rows within the declared bounds",scratch(async directory=>{
 const trace=treeCopyTraceV1(directory);
 for(let index=0;index<TREE_COPY_POLICY_V1.traceMaximumRows+20;index++)trace({event:"done",id:String(index),pid:1,start:index,source:"s".repeat(100),target:"t"});
 const held=rows(directory);
 expect(held.length).toBeLessThanOrEqual(TREE_COPY_POLICY_V1.traceMaximumRows);
 expect(Buffer.byteLength(readFileSync(join(directory,"exit.log"),"utf8"))).toBeLessThanOrEqual(TREE_COPY_POLICY_V1.traceMaximumBytes+1);
}));

test("a copy whose process is killed leaves its start row without an end row",scratch(async directory=>{
 const source=join(directory,"source");mkdirSync(source);
 for(let index=0;index<TREE_COPY_POLICY_V1.tracedFromEntries*2;index++)writeFileSync(join(source,String(index)),"x");
 const helper=fileURLToPath(new URL("../../../../../../../🔨️modules/📁️filesystem/🐜️tree-copy/🟦️.ts",import.meta.url)),log=fileURLToPath(new URL("../🟦️.ts",import.meta.url));
 const program=`import {copyTreeV1} from ${JSON.stringify(helper)};import {treeCopyTraceV1} from ${JSON.stringify(log)};await copyTreeV1(${JSON.stringify(source)},${JSON.stringify(join(directory,"target"))},{trace:treeCopyTraceV1(${JSON.stringify(directory)}),rest:async()=>{},proceed:async()=>{if(++globalThis.asked>2){console.log("held");await new Promise(()=>setInterval(()=>{},1000));}}});`;
 const child=spawn(process.execPath,["-e","globalThis.asked=0;"+program],{stdio:["ignore","pipe","inherit"]});
 await new Promise<void>((done,fail)=>{child.stdout.once("data",()=>done());child.once("exit",code=>fail(new Error("ended with "+code)));});
 child.removeAllListeners("exit");const ended=new Promise(done=>child.once("exit",done));child.kill("SIGKILL");await ended;
 expect(rows(directory).map(row=>[row.event,row.source])).toEqual([["started",source]]);
}),60000);
