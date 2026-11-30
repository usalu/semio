import {afterAll,describe,expect,test} from "bun:test";
import {chmodSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {spawnSync} from "node:child_process";
import {SLICE_LAB_POLICY_V1 as P,readSliceLabOptionsV1,sliceLabReportV1,sliceLabVerdictV1,treeChurnV1,type SliceLabSampleV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🔬️slice-lab/🟦️.ts";
import {editFrozenFileV1,freezeSliceLabRootV1,frozenRootV1,linkAmbientV1,cloneFrozenRootV1} from "../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🔬️slice-lab/🧊️frozen/🟦️.ts";

/** 🧊️ The frozen view of the slice lab: a clone of the files a read sees, outside the tree, with a git index of its own, in which a later edit of the live tree is invisible and the churn reads 0. */
const git=(cwd:string,...args:string[])=>spawnSync("git",["-c","core.fsmonitor=false","-c","core.quotepath=off",...args],{cwd,encoding:"utf8"});
const fixture=():string=>{
 const root=mkdtempSync(join(tmpdir(),"frz-live-"));
 git(root,"init","-q");
 mkdirSync(join(root,"🧰️framework","lib"),{recursive:true});mkdirSync(join(root,".🧬semio","🦑️repo","🎫️tickets","t1"),{recursive:true});mkdirSync(join(root,"deps-store","pkg"),{recursive:true});mkdirSync(join(root,"deps-store","@semio-tech"),{recursive:true});symlinkSync("deps-store",join(root,"node_modules"));symlinkSync(join(root,"🧰️framework","lib"),join(root,"deps-store","workspace-pkg"));mkdirSync(join(root,".cache","b","d","m","j"),{recursive:true});
 writeFileSync(join(root,".gitignore"),"node_modules\ndeps-store\nignored.txt\nout\n.cache\n");
 writeFileSync(join(root,"🧰️framework","lib","a.ts"),"export const a=1;\n");writeFileSync(join(root,"🧰️framework","lib","tool.sh"),"#!/bin/sh\n");chmodSync(join(root,"🧰️framework","lib","tool.sh"),0o755);
 symlinkSync("a.ts",join(root,"🧰️framework","lib","link.ts"));symlinkSync("/nonexistent-store/deps",join(root,"🧰️framework","lib","node_modules"));
 writeFileSync(join(root,".🧬semio","🦑️repo","🎫️tickets","t1","note.md"),"ticket\n");writeFileSync(join(root,"ignored.txt"),"i");
 git(root,"add",".gitignore","🧰️framework");git(root,"add","-f",join(".🧬semio","🦑️repo","🎫️tickets","t1","note.md"));
 writeFileSync(join(root,"🧰️framework","lib","untracked.ts"),"export const u=1;\n");
 return root;
};
const tree=(root:string)=>spawnSync("find",[".","-path","./.git","-prune","-o","-print"],{cwd:root,encoding:"utf8"}).stdout.split("\n").filter(Boolean).sort();
describe("frozen slice lab root",()=>{
 const live=fixture(),work=mkdtempSync(join(tmpdir(),"frz-work-")),frozen=join(work,"r");
 const result=freezeSliceLabRootV1(live,frozen);
 test("the frozen root holds the tracked and the untracked files the build sees, not the ignored, ambient or excluded ones",()=>{
  const paths=tree(frozen);
  expect(paths).toContain("./🧰️framework/lib/a.ts");expect(paths).toContain("./🧰️framework/lib/untracked.ts");expect(paths).toContain("./.gitignore");
  expect(paths.filter(path=>path.includes("node_modules")||path.includes(".cache"))).toEqual(["./.cache","./.cache/b","./.cache/b/d","./.cache/b/d/m","./.cache/b/d/m/j","./node_modules","./node_modules/pkg","./🧰️framework/lib/node_modules"]);expect(lstatSync(join(frozen,"node_modules")).isDirectory()).toBe(true);expect(readlinkSync(join(frozen,"node_modules","pkg"))).toBe(join(realpathSync(live),"deps-store","pkg"));expect(existsSync(join(frozen,"node_modules","@semio-tech"))).toBe(false);expect(existsSync(join(frozen,"node_modules","workspace-pkg"))).toBe(false);expect(paths.some(path=>path.includes("ignored.txt"))).toBe(false);expect(paths.some(path=>path.includes("🎫️tickets"))).toBe(false);
  expect(result.files).toBe(5);expect(result.tracked).toBe(4);expect(result.excluded).toBe(1);expect(result.ambient).toBe(3);expect(lstatSync(join(frozen,".cache")).isDirectory()).toBe(true);expect(readlinkSync(join(frozen,".cache","b","d","m","j"))).toBe(join(live,".cache","b","d","m","j"));
  expect(readlinkSync(join(frozen,"🧰️framework","lib","node_modules"))).toBe("/nonexistent-store/deps");expect(linkAmbientV1(live,frozen)).toBe(0);
  expect(P.frozen.exclude).toContain(".🧬semio/🦑️repo/🎫️tickets");
 });
 test("contents, executable bit and symbolic links are exactly those of the live tree (diff -r as the independent check)",()=>{
  expect(readFileSync(join(frozen,"🧰️framework","lib","a.ts"),"utf8")).toBe("export const a=1;\n");
  expect(lstatSync(join(frozen,"🧰️framework","lib","tool.sh")).mode&0o111).not.toBe(0);
  expect(readlinkSync(join(frozen,"🧰️framework","lib","link.ts"))).toBe("a.ts");
  const diff=spawnSync("diff",["-r","--no-dereference","-x",".git","-x","node_modules","-x","ignored.txt","-x","deps-store","-x","🎫️tickets",live,frozen],{encoding:"utf8"});
  expect(diff.stdout.split("\n").filter(line=>line.startsWith("Only in")&&!line.includes(".🧬semio")&&!line.includes("🦑️repo"))).toEqual([]);
 });
 test("git of the frozen root lists the same tracked and untracked files as git of the live tree (minus the excluded ones), and has a HEAD",()=>{
  const names=(root:string,...args:string[])=>git(root,"ls-files",...args).stdout.split("\n").filter(Boolean).sort();
  expect(names(frozen,"--cached")).toEqual(names(live,"--cached").filter(name=>!name.includes("🎫️tickets")));
  expect(names(frozen,"--others","--exclude-standard")).toEqual(names(live,"--others","--exclude-standard"));
  expect(git(frozen,"rev-parse","--verify","HEAD").status).toBe(0);
 });
 test("an edit of the live tree after the freeze is invisible in the frozen root, and the frozen churn reads 0 while the live churn sees the edit",()=>{
  const marker=join(work,"marker"),future=new Date(Date.now()+60000);writeFileSync(marker,"");utimesSync(marker,new Date(),new Date());
  for(const [name,text] of [["a.ts","export const a=2;\n"],["b.ts","new\n"]] as const){writeFileSync(join(live,"🧰️framework","lib",name),text);utimesSync(join(live,"🧰️framework","lib",name),future,future);}
  expect(readFileSync(join(frozen,"🧰️framework","lib","a.ts"),"utf8")).toBe("export const a=1;\n");
  expect(existsSync(join(frozen,"🧰️framework","lib","b.ts"))).toBe(false);
  expect(treeChurnV1(frozen,marker).count).toBe(0);
  expect(treeChurnV1(live,marker).count).toBe(2);
 });
 test("the options accept frozen and the verdict of a frozen run fails when the frozen view changed",()=>{
  const options=readSliceLabOptionsV1({machines:1,memoryMegabytes:16384,cores:8,slice:["a"],timeoutSeconds:60,frozen:true});
  expect(options.frozen).toBe(true);
  expect(()=>readSliceLabOptionsV1({...options,frozen:"yes"})).toThrow();
  const two={...options,machines:2,stagger:-1,edit:"a/b.ts"};
  expect(readSliceLabOptionsV1(two).edit).toBe("a/b.ts");
  const {frozen:_unfrozen,...plain}=two as typeof two&{frozen?:boolean};expect(()=>readSliceLabOptionsV1(plain)).toThrow();
  expect(readSliceLabOptionsV1({...plain,stages:"all"}).edit).toBe("a/b.ts");expect(()=>readSliceLabOptionsV1({...plain,stages:"all",skip:["dependencies"]})).toThrow();expect(()=>readSliceLabOptionsV1({...two,machines:1})).toThrow();expect(()=>readSliceLabOptionsV1({...two,stagger:0})).toThrow();
  expect(readSliceLabOptionsV1({...plain,frozenDirectory:"/tmp/x"}).frozenDirectory).toBe("/tmp/x");
  const sample:SliceLabSampleV1={atSeconds:2,machine:"m1",stage:"workspace",state:"running",phase:null,done:null,total:null,owners:{},processes:1,busy:0,footprintMegabytes:1,cpu:0,loopLagMs:null,activity:"-"};
  const input={options,machines:["m1"],samples:[sample],results:{m1:{ready:true,failure:null,timings:[]}},duplicateOwners:0,leftoverProcesses:0,leftoverImages:0,elapsedSeconds:3,load:1,timedOut:false,frozen:{files:5,megabytes:1,seconds:1,drift:3}};
  expect(sliceLabVerdictV1({...input,churn:{count:0,sample:[]}}).pass).toBe(true);
  const moved=sliceLabVerdictV1({...input,churn:{count:2,sample:["x"]}});
  expect(moved.pass).toBe(false);
  expect(sliceLabReportV1("en",options,moved,[])).toContain("frozen view");
  expect(sliceLabReportV1("de",options,moved,[])).toContain("eingefroren");
 });
 test("a named frozen root is built once and reused, and one edited file is written and taken back",()=>{
  const named=join(work,"named"),first=frozenRootV1(live,named),after=join(work,"after");writeFileSync(after,"");utimesSync(after,new Date(Date.now()+1000),new Date(Date.now()+1000));
  expect(first.reused).toBe(false);expect(existsSync(`${named}.frozen.json`)).toBe(true);
  writeFileSync(join(live,"🧰️framework","lib","late.ts"),"late\n");
  const second=frozenRootV1(live,named);
  expect(second.reused).toBe(true);expect(second.files).toBe(first.files);expect(existsSync(join(named,"🧰️framework","lib","late.ts"))).toBe(false);
  const file=join(named,"🧰️framework","lib","a.ts"),original=readFileSync(file,"utf8"),restore=editFrozenFileV1(named,join("🧰️framework","lib","a.ts"));
  expect(readFileSync(file,"utf8")).toBe(original+"\n");expect(readFileSync(join(frozen,"🧰️framework","lib","a.ts"),"utf8")).toBe("export const a=1;\n");
  restore();expect(readFileSync(file,"utf8")).toBe(original);
  expect(treeChurnV1(named,after,[join("🧰️framework","lib","a.ts")]).count).toBe(0);
 });
 test("the churn of a frozen view counts changed source files anywhere in it and leaves out ignored build outputs",()=>{
  const after=join(work,"whole");writeFileSync(after,"");utimesSync(after,new Date(),new Date());const future=new Date(Date.now()+60000);
  mkdirSync(join(frozen,"out"),{recursive:true});writeFileSync(join(frozen,"out","x.o"),"1");writeFileSync(join(frozen,"ignored.txt"),"2");writeFileSync(join(frozen,"top.ts"),"3");
  for(const name of ["out/x.o","ignored.txt","top.ts"])utimesSync(join(frozen,name),future,future);
  expect(treeChurnV1(frozen,after,[],true).sample).toEqual(["top.ts"]);
  expect(treeChurnV1(frozen,after,[],false).count).toBe(0);
 });
 test("a failed materialization cannot publish a named frozen snapshot",()=>{
  const cases=JSON.parse(readFileSync(join(import.meta.dir,"freeze-errors.json"),"utf8")) as {entry:string;target:string}[];
  for(const [index,row] of cases.entries()){
   const root=join(work,`bad-${index}`),target=join(root,row.entry);
   mkdirSync(join(target,".."),{recursive:true});
   if(row.target==="directory")mkdirSync(target);else writeFileSync(target,"retain");
   const oracle=spawnSync("python3",["-c","import os,shutil,sys; s,d=sys.argv[1:]; os.symlink(os.readlink(s),d) if os.path.islink(s) else shutil.copyfile(s,d)",join(live,row.entry),target],{encoding:"utf8"});
   expect(oracle.status).toBe(1);
   expect(()=>freezeSliceLabRootV1(live,root)).toThrow();
   expect(()=>frozenRootV1(live,root)).toThrow();
   expect(existsSync(`${root}.frozen.json`)).toBe(false);
  }
 });
 test("a named freeze never includes a previous unfinished tree",()=>{
  const root=join(work,"unfinished");mkdirSync(root);writeFileSync(join(root,"unrelated"),"keep");
  expect(()=>frozenRootV1(live,root)).toThrow();
  expect(readFileSync(join(root,"unrelated"),"utf8")).toBe("keep");
  expect(existsSync(`${root}.frozen.json`)).toBe(false);
 });
 test("a dependency bootstrap gets a private snapshot without live dependency bindings",()=>{
  const root=join(work,"cold"),machine=join(work,"private");
  const snapshot=frozenRootV1(live,root,false);
  expect(snapshot.ambient).toBe(0);
  expect(()=>frozenRootV1(live,root,true)).toThrow();
  cloneFrozenRootV1(root,live,machine,false);
  const paths=["node_modules",".cache/b/d/m/j","🧰️framework/lib/node_modules"];
  for(const view of [root,machine]){
   const observed=spawnSync("python3",["-c","import json,os,sys; print(json.dumps([os.path.lexists(os.path.join(sys.argv[1],p)) for p in sys.argv[2:]]))",view,...paths],{encoding:"utf8"});
   expect(JSON.parse(observed.stdout)).toEqual(paths.map(()=>false));
   expect(readFileSync(join(view,"🧰️framework/lib/link.ts"),"utf8")).toBe(readFileSync(join(live,"🧰️framework/lib/a.ts"),"utf8"));
  }
 });
 test("restoring the lab edit preserves a build replacement",()=>{
  const root=join(work,"changed");mkdirSync(root);
  const file=join(root,"input");writeFileSync(file,"before");
  const restore=editFrozenFileV1(root,"input");
  writeFileSync(join(root,"new"),"built");renameSync(join(root,"new"),file);
  restore();expect(readFileSync(file,"utf8")).toBe("built");
 });
 afterAll(()=>{rmSync(live,{recursive:true,force:true});rmSync(work,{recursive:true,force:true});});
});

describe("machine checkout of a frozen root",()=>{
 test("a machine's checkout equals the frozen root file for file (diff -r as the independent check), starts without state, has the ambient links, and an edit in it never reaches the frozen root",()=>{
  const live=fixture(),work=realpathSync(mkdtempSync(join(tmpdir(),"frz-mc-"))),frozen=join(work,"r"),own=join(work,"m1","r");
  try{
   freezeSliceLabRootV1(live,frozen);
   mkdirSync(join(frozen,".cache","b","junk"),{recursive:true});writeFileSync(join(frozen,".cache","b","junk","x"),"left by an earlier run");
   const made=cloneFrozenRootV1(frozen,live,own);
   expect(made.root).toBe(own);
   const diff=spawnSync("diff",["-r","-q","--no-dereference",frozen,own],{encoding:"utf8"}).stdout.split("\n").filter(Boolean);
   expect(diff.every(line=>line.includes(".cache"))).toBe(true);
   expect(existsSync(join(own,".cache","b","junk"))).toBe(false);
   expect(readFileSync(join(frozen,".cache","b","junk","x"),"utf8")).toBe("left by an earlier run");
   expect(readFileSync(join(own,"🧰️framework","lib","a.ts"),"utf8")).toBe("export const a=1;\n");
   expect(readlinkSync(join(own,"🧰️framework","lib","link.ts"))).toBe("a.ts");
   expect(lstatSync(join(own,"node_modules")).isDirectory()).toBe(true);
   for(const name of P.frozen.ambient)if(existsSync(join(live,name)))expect(readlinkSync(join(own,name))).toBe(join(live,name));
   writeFileSync(join(own,"🧰️framework","lib","a.ts"),"export const a=2;\n");
   expect(readFileSync(join(frozen,"🧰️framework","lib","a.ts"),"utf8")).toBe("export const a=1;\n");
   expect(()=>cloneFrozenRootV1(frozen,live,own)).toThrow(/exists/u);
  }finally{rmSync(work,{recursive:true,force:true});rmSync(live,{recursive:true,force:true});}
 });
});
