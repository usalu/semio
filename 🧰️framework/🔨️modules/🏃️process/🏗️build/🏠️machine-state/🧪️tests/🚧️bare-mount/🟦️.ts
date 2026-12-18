/** 🚧️ Contract: the one resolver of machine state paths refuses a path below the mount point of a cache image while no image is mounted there (a fake unmounted directory shares its parent's device).
 * @see ../../🟦️.ts
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {machinePathV1,requireMachineImageMountedBelowV1,type MachineImagePortsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json";

test("every vector: a path below an unmounted cache image mount point is refused with a bilingual coded error",()=>{
 const saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY,live=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 try{
  for(const row of vectors){
   const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-machine-"));
   try{
    const directory=join(root,".cache","b","r");mkdirSync(directory,{recursive:true});
    if(row.image)writeFileSync(join(directory,"fixed.dmg"),"");
    if(row.mountDirectory)mkdirSync(join(directory,"m"));
    if(row.refused){
     let caught:(Error&{code?:string})|undefined;try{machinePathV1(root,...row.segments);}catch(error){caught=error as Error;}
     expect(caught?.code,row.id).toBe("image-not-mounted");
     expect(caught?.message,row.id).toContain(" / ");
    }else expect(machinePathV1(root,...row.segments),row.id).toBe(join(root,...row.segments));
   }finally{rmSync(root,{recursive:true,force:true});}
  }
 }finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;if(live!==undefined)process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=live;}
});

test("an unmounted cache image is attached on demand before the path is used: the opener runs once for its partition, a lasting failure still refuses, and the mount point itself, moved state and other paths never attach",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-machine-"));
 try{
  const directory=join(root,".cache","b","l");mkdirSync(join(directory,"m"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"");
  const calls:string[]=[],ports=(attaches:boolean):MachineImagePortsV1=>{let mounted=false;return{mounted:()=>mounted,attach:(at,partition)=>{calls.push(at+"|"+partition);mounted=attaches;return attaches;}};};
  const target=join(directory,"m","data");
  requireMachineImageMountedBelowV1(target,[".cache","b","l","m","data"],ports(true));
  expect(calls).toEqual([root+"|l"]);
  let caught:(Error&{code?:string})|undefined;try{requireMachineImageMountedBelowV1(target,[".cache","b","l","m","data"],ports(false));}catch(error){caught=error as Error;}
  expect(caught?.code).toBe("image-not-mounted");expect(calls.length).toBe(2);
  requireMachineImageMountedBelowV1(join(directory,"m"),[".cache","b","l","m"],ports(false));requireMachineImageMountedBelowV1(join(root,".cache","f","x"),[".cache","f","x"],ports(false));
  expect(calls.length).toBe(2);
  const moved=join(root,"state","b","l");mkdirSync(join(moved,"m"),{recursive:true});writeFileSync(join(moved,"fixed.dmg"),"");
  expect(()=>requireMachineImageMountedBelowV1(join(moved,"m","data"),[".cache","b","l","m","data"],ports(true))).toThrow("Refusing");
  expect(calls.length).toBe(2);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a mounted but read-only cache image is handed to the opener once per mount point; a writable one and a state that is not the checkout's own never are",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-machine-"));
 try{
  const directory=join(root,".cache","b","r");mkdirSync(join(directory,"m"),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"");
  const calls:string[]=[],ports=(writable:boolean):MachineImagePortsV1=>({mounted:()=>true,writable:()=>writable,attach:(at,partition)=>{calls.push(at+"|"+partition);return true;}});
  const target=join(directory,"m","data"),segments=[".cache","b","r","m","data"];
  requireMachineImageMountedBelowV1(target,segments,ports(true));expect(calls).toEqual([]);
  requireMachineImageMountedBelowV1(target,segments,ports(false));expect(calls).toEqual([root+"|r"]);
  requireMachineImageMountedBelowV1(target,segments,ports(false));expect(calls.length).toBe(1);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a bare mount point of a partition without any image is settled so the partition is born as on a fresh machine: an empty one is removed, content moves whole into the sibling stranded directory and nothing is deleted",()=>{
 if(process.platform!=="darwin")return;
 const saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY,live=process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT;
 for(const content of [false,true]){
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-machine-"));
  try{
   const directory=join(root,".cache","b","l"),segments=[".cache","b","l","m","data"];mkdirSync(join(directory,"m",...(content?["data"]:[])),{recursive:true});
   if(content)writeFileSync(join(directory,"m","data","lease.db"),"held");
   const ports:MachineImagePortsV1={mounted:()=>false,attach:()=>false};
   requireMachineImageMountedBelowV1(join(root,...segments),segments,ports);
   expect(existsSync(join(directory,"m"))).toBe(false);
   const stranded=readdirSync(join(root,".cache","b")).filter(name=>name.startsWith("l-stranded-"));
   expect(stranded.length).toBe(content?1:0);
   if(content)expect(readFileSync(join(root,".cache","b",stranded[0],"data","lease.db"),"utf8")).toBe("held");
   requireMachineImageMountedBelowV1(join(root,...segments),segments,ports);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
 if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;if(live!==undefined)process.env.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT=live;
});
