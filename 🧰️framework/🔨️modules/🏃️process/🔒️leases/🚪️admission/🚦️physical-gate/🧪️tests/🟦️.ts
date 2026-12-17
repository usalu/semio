import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {preparePhysicalGateV1} from "../🟦️.ts";
import {runToolSyncV1} from "../../../../🧰️tools/🏃️run/🟦️.ts";
import vector from "./🔣️.json" with {type:"json"};

test("writer excludes later readers while the body drains",()=>{
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Physical gate test artifact directory required");mkdirSync(root,{recursive:true});
 const directory=mkdtempSync(join(root,"physical-gate-")),turn=join(directory,"turn"),body=join(directory,"body");
 const prior=preparePhysicalGateV1(turn,body,"reader"),writer=preparePhysicalGateV1(turn,body,"writer"),later=preparePhysicalGateV1(turn,body,"reader");
 const observe=(path:string)=>{const oracle=join(import.meta.dir,"../../../📁️physical/🧪️tests/🔁️lock-attempts/🐍️oracle.py"),result=runToolSyncV1("python",["-I",oracle,path,"shared"],{encoding:"utf8",caller:import.meta.url,timeout:10000});if(result.status!==0)throw Error(result.stderr.toString());return result.stdout.toString().trim()==="true";};
 try{
  const actual=[prior.tryTake(),writer.tryTake(),later.tryTake(),observe(turn)];
  for(let i=0;i<64;i++){const contender=preparePhysicalGateV1(turn,body,"reader");try{expect(contender.tryTake()).toBe(false);}finally{contender.close();}}
  prior.close();actual.push(writer.tryTake(),observe(body));writer.close();actual.push(later.tryTake());
  expect(actual).toEqual(vector.writerDrain);
 }finally{later.close();writer.close();prior.close();rmSync(directory,{recursive:true,force:true});}
});

test("closing a draining writer releases its turnstile",()=>{
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Physical gate test artifact directory required");mkdirSync(root,{recursive:true});
 const directory=mkdtempSync(join(root,"physical-gate-cancel-")),turn=join(directory,"turn"),body=join(directory,"body");
 const prior=preparePhysicalGateV1(turn,body,"reader"),writer=preparePhysicalGateV1(turn,body,"writer"),later=preparePhysicalGateV1(turn,body,"reader");
 try{expect(prior.tryTake()).toBe(true);expect(writer.tryTake()).toBe(false);expect(later.tryTake()).toBe(false);writer.close();expect(later.tryTake()).toBe(true);}
 finally{later.close();writer.close();prior.close();rmSync(directory,{recursive:true,force:true});}
});

test("a writer refuses a replaced turnstile while draining",()=>{
 if(process.platform==="win32")return;
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Physical gate test artifact directory required");mkdirSync(root,{recursive:true});
 const directory=mkdtempSync(join(root,"physical-gate-identity-")),turn=join(directory,"turn"),body=join(directory,"body");
 const prior=preparePhysicalGateV1(turn,body,"reader"),writer=preparePhysicalGateV1(turn,body,"writer");
 try{expect(prior.tryTake()).toBe(true);expect(writer.tryTake()).toBe(false);renameSync(turn,join(directory,"old-turn"));writeFileSync(turn,"");expect(()=>writer.tryTake()).toThrow();}
 finally{writer.close();prior.close();rmSync(directory,{recursive:true,force:true});}
});

test("a symlink cannot be used as a turnstile",()=>{
 if(process.platform==="win32")return;
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Physical gate test artifact directory required");mkdirSync(root,{recursive:true});
 const directory=mkdtempSync(join(root,"physical-gate-link-")),target=join(directory,"target"),turn=join(directory,"turn");
 try{writeFileSync(target,"");symlinkSync(target,turn);expect(()=>preparePhysicalGateV1(turn,join(directory,"body"),"writer")).toThrow();}
 finally{rmSync(directory,{recursive:true,force:true});}
});

test("a held writer detects a replaced turnstile",()=>{
 if(process.platform==="win32")return;
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("Physical gate test artifact directory required");mkdirSync(root,{recursive:true});
 const directory=mkdtempSync(join(root,"physical-gate-held-")),turn=join(directory,"turn");const writer=preparePhysicalGateV1(turn,join(directory,"body"),"writer");
 try{expect(writer.tryTake()).toBe(true);renameSync(turn,join(directory,"old-turn"));writeFileSync(turn,"");expect(()=>writer.check()).toThrow();}
 finally{writer.close();rmSync(directory,{recursive:true,force:true});}
});
