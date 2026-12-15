import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative,sep} from "node:path";
import fixture from "./🧫️fixtures/🔣️.json";
import componentSchema from "../🧬️schema/🔣️.json";
import {measureUnitsV1,unitProfilesV1,type UnitImagesV1} from "../🟦️.ts";

const hour=3600000;

function unit(store:string,profile:string,crate:string,hash:string,bytes:number,ageHours:number){
 const path=join(store,profile,"build",crate,hash);mkdirSync(join(path,"fingerprint"),{recursive:true});mkdirSync(join(path,"out"),{recursive:true});
 writeFileSync(join(path,"fingerprint","invoked.timestamp"),"x");writeFileSync(join(path,".lock"),"");writeFileSync(join(path,"out","lib.rlib"),Buffer.alloc(bytes,1));
 const when=(Date.now()-ageHours*hour)/1000;for(const target of[join(path,"out","lib.rlib"),join(path,"fingerprint","invoked.timestamp"),join(path,"fingerprint"),join(path,"out"),join(path,".lock"),path])utimesSync(target,when,when);
 return path;
}

const imagesOf=(vector:{mounts:readonly{prefix:string;id:string}[];needs:Readonly<Record<string,number|undefined>>;budgets?:Readonly<Record<string,number|undefined>>}):UnitImagesV1=>({of:path=>vector.mounts.filter(mount=>path.startsWith(mount.prefix+"/")).sort((left,right)=>right.prefix.length-left.prefix.length)[0]?.id??"home",needBytes:id=>vector.needs[id]??0,budgetBytes:id=>vector.budgets?.[id],satisfied:()=>false});

test("profiles are found below the declared bases at two levels, units need a fingerprint, and measuring reads sizes and last change from the files",async()=>{
 const root=mkdtempSync(join(realpathSync(tmpdir()),"units-")),store=join(root,"m");
 try{
  const first=unit(store,"b/p/prototype","serde","aaaa",65536,5),second=unit(store,"b/p/wasm32-unknown-unknown/prototype","serde","bbbb",131072,30);unit(store,"u/l/d/prototype","tokio","cccc",4096,1);
  mkdirSync(join(store,"b/p/prototype/build/serde/notaunit/out"),{recursive:true});mkdirSync(join(store,"b/p/prototype/incremental"),{recursive:true});
  expect(unitProfilesV1(store).map(row=>relative(store,row.profileDirectory).split(sep).join("/"))).toEqual(["b/p/prototype","b/p/wasm32-unknown-unknown/prototype","u/l/d/prototype"]);
  expect(unitProfilesV1(store).map(row=>row.profile)).toEqual(["prototype","prototype","prototype"]);expect(unitProfilesV1(store)[1]!.buildDirectory).toBe(join(store,"b/p"));
  const now=Date.now(),rows=await measureUnitsV1(unitProfilesV1(store),{nowMs:now,busy:()=>false,lock:()=>"missing"});
  expect(rows.length).toBe(3);const byPath=new Map(rows.map(row=>[row.path,row]));
  expect(byPath.get(first)!.bytes).toBeGreaterThanOrEqual(65536);expect(Math.abs(now-byPath.get(first)!.lastUsedMs-5*hour)).toBeLessThan(120000);expect(Math.abs(now-byPath.get(second)!.lastUsedMs-30*hour)).toBeLessThan(120000);
  expect(rows.every(row=>!row.held)).toBe(true);
  const unsupported=await measureUnitsV1(unitProfilesV1(store),{nowMs:now,busy:()=>false,lock:()=>"unsupported"});expect(unsupported.map(row=>row.held)).toEqual([false,false,true]);
  const leased=await measureUnitsV1(unitProfilesV1(store),{nowMs:now,busy:()=>true,lock:()=>"missing"});expect(leased.every(row=>row.held),"a profile compilers hold keeps the units its builds use (one variant each is the newest)").toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("canonical lane discovery separates build profiles from marker namespaces and preserves explicit target ownership",()=>{const root=mkdtempSync(join(tmpdir(),"lane-scan-"));try{for(const path of fixture.discovery.directories)mkdirSync(join(root,path),{recursive:true});expect(new Ajv({strict:false}).validate({...componentSchema, $ref:"#/definitions/Discovery"},fixture.discovery)).toBe(true);const profiles=unitProfilesV1(root);for(const row of profiles.filter(row=>relative(root,row.profileDirectory).split(sep)[3]==="b"))expect(row.buildDirectory).toBe(join(root,"u/l/d1/b"));const found=profiles.map(row=>join(row.profileDirectory,"build"));expect(found.map(path=>path.slice(root.length+1).replaceAll("\\","/")).sort()).toEqual(fixture.discovery.expected);expect(existsSync(join(root,"u/l/d1/v/prototype/build"))).toBe(true);expect(existsSync(join(root,"u/l/d1/m/prototype/build"))).toBe(true);}finally{rmSync(root,{recursive:true,force:true});}});
