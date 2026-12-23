import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {stageOverlayNameV1,stageOverlayLockV1} from "../../🟦️.ts";
import {stageOverlayHolderV1,stageOverlayLockStateV1,stageOverlayPartsV1,toolOverlayV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch=(body:(directory:string)=>void)=>()=>{const directory=mkdtempSync(join(tmpdir(),"stage-retention-"));try{body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const oracle=():{parts:readonly {stem:string|null;form:string|null}[];holders:readonly (string|null)[];owned:readonly boolean[]}=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8",cwd:tmpdir()});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};

test("the overlay and its siblings are named as the corpus and the independent Python oracle say",()=>{
 const python=oracle();
 for(const [index,row] of fixture.parts.entries()){
  const got=stageOverlayPartsV1(row.name);
  expect({stem:got?.stem??null,form:got?.form??null},row.name).toEqual({stem:row.stem,form:row.form});
  expect(python.parts[index],row.name).toEqual({stem:row.stem,form:row.form});
 }
});

test("every name of the overlay path function is an overlay of the retention rule",()=>{
 for(const [stage,lane] of [["/repo/stage/a","agent"],["/x","a b"],["/y","🙂"],["/z",""]])expect(stageOverlayPartsV1(stageOverlayNameV1(stage,lane))?.form).toBeUndefined();
 expect(stageOverlayPartsV1(stageOverlayNameV1("/repo/stage/a","agent")+".lock")?.form).toBe(".lock");
});

test("what holds a unit follows the corpus and the Python oracle for every lock state",scratch(directory=>{
 const python=oracle();
 for(const [index,row] of fixture.holders.entries()){
  const base=join(directory,String(index));mkdirSync(base);
  const stem=stageOverlayPartsV1(row.name)?.stem;
  if(row.overlay&&stem!==undefined)mkdirSync(join(base,stem));
  const got=stageOverlayHolderV1(join(base,row.name),()=>row.lock as "free"|"held"|"unknown",row.removing)??null;
  expect(got,row.name+" "+row.lock+" "+row.removing).toBe(row.holder);
  expect(python.holders[index],row.name+" "+row.lock+" "+row.removing).toBe(row.holder);
 }
}));

test("the kernel lock of a running stage is seen as held by file lock, never by the file time, and a released or absent lock is free",scratch(directory=>{
 const lock=join(directory,"st-agent-0a1b2c.lock");
 expect(stageOverlayLockStateV1(lock)).toBe("free");
 const overlay=join(directory,"st-agent-0a1b2c");
 const release=stageOverlayLockV1(overlay);
 try{
  expect(stageOverlayLockStateV1(overlay+".lock")).toBe("held");
  expect(stageOverlayHolderV1(overlay)).toBe("lock:st-agent-0a1b2c");
  expect(stageOverlayHolderV1(overlay+".lock")).toBe("lock:st-agent-0a1b2c");
 }finally{release();}
 expect(stageOverlayLockStateV1(overlay+".lock")).toBe("free");
 expect(stageOverlayHolderV1(overlay)).toBeUndefined();
 const second=preparePersistentPhysicalLockV1(overlay+".lock");
 try{expect(second.tryLock("exclusive")).toBe(true);expect(stageOverlayLockStateV1(overlay+".lock")).toBe("held");}finally{second.close();}
 writeFileSync(join(directory,"st-other-ffffff.lock"),"");
 expect(stageOverlayLockStateV1(join(directory,"st-other-ffffff.lock"))).toBe("free");
}));

test("a host that cannot probe the lock keeps the overlay",scratch(directory=>{
 const lock=join(directory,"st-agent-0a1b2c.lock");writeFileSync(lock,"");
 expect(stageOverlayLockStateV1(lock,()=>{throw Error("no ffi");})).toBe("unknown");
 expect(stageOverlayLockStateV1(lock,()=>({retain:()=>{throw Error("identity");},tryLock:()=>true,verify:()=>{},close:()=>{}}))).toBe("unknown");
}));

test("only a folder with a tool-given name and the tool's mark counts as made by the tool",scratch(directory=>{
 const python=oracle();
 for(const [index,row] of fixture.owned.entries()){
  const base=join(directory,String(index)),path=join(base,row.name),stem=stageOverlayPartsV1(row.name)?.stem??row.name;
  mkdirSync(base,{recursive:true});
  if(row.directory)mkdirSync(path);else writeFileSync(path,"x");
  for(const suffix of row.beside)writeFileSync(join(base,stem+suffix),"x");
  if(row.marker)writeFileSync(join(path,".land-overlay"),"x");
  if(row.overlay)mkdirSync(join(base,stem),{recursive:true});
  expect(toolOverlayV1(base,row.name),row.name+" "+index).toBe(row.owned);
  expect(python.owned[index],row.name+" "+index).toBe(row.owned);
 }
}));
