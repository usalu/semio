import {expect,test} from "bun:test";
import {chmodSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {rebirthCompilerChildV1,type CompilerChildRebirthPortsV1} from "../../🟦️.ts";
import {compilerLeftoverHoldersV1,compilerOpenFileQuestionV1,realHolderPortsV1} from "../../../🫳️holders.ts";
import {askHoldersSyncV1} from "../../../../../../../../../../../../../../🔨️modules/🏃️process/🔎️holder-census/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

const unit=1073741824;

test.skipIf(process.platform==="win32").each(corpus.cases)("the real census decides about the tear-down: $name",async row=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-unknown-holders-"))),child=join(root,"child"),program=join(root,"lsof"),events:string[]=[];
 try{
  mkdirSync(child);writeFileSync(join(child,"unit"),"x");writeFileSync(program,"#!/bin/sh\nHOLDER="+process.ppid+"\n"+row.script+"\n");chmodSync(program,0o755);
  const holders=()=>compilerLeftoverHoldersV1(join(root,"leases"),child,{...realHolderPortsV1,open:directory=>askHoldersSyncV1(compilerOpenFileQuestionV1(directory,false),undefined,{program,args:[],milliseconds:1000,maximumBytes:65536})});
  const ports:CompilerChildRebirthPortsV1={path:child,facts:()=>({committed:true,pinnedFilesystemBytes:4*unit,quotedFilesystemBytes:8*unit}),content:async()=>[],cleanupEmpty:async()=>{},room:()=>({fits:true,floorBytes:0}),holders,gate:async()=>({release:()=>{events.push("release");}}),retire:async()=>{events.push("retire");},birth:async()=>{events.push("birth");},born:()=>true,publish:async()=>{},say:()=>{},pause:async()=>{},now:()=>0};
  const outcome=await rebirthCompilerChildV1(ports,{signal:new AbortController().signal},"opportunistic");
  expect({verdict:outcome.verdict,torn:events.includes("retire")}).toEqual({verdict:row.torn?"reborn":"busy",torn:row.torn});
 }finally{rmSync(root,{recursive:true,force:true});}
},60_000);
