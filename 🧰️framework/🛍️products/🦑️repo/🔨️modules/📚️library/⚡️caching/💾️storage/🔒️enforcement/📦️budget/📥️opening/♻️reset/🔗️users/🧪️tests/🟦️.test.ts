import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import cases from "./🟦️.json";
import {dependencyImageSnapshotLinksV1,dependencyImageSnapshotRootsV1,dependencyImageUseReasonV1,dependencyImageUsersV1} from "../🟦️.ts";

const build=(base:string,roots:readonly {name:string;link:string|null}[])=>{
 for(const root of roots){
  const directory=join(base,root.name);mkdirSync(directory,{recursive:true});
  if(root.link!==null)symlinkSync(join(base,root.link),join(directory,"node_modules"));
 }
};

test("snapshot links into the dependency image are users and nothing else is, with an independent oracle",()=>{
 for(const row of cases.cases){
  const base=mkdtempSync(join(tmpdir(),"semio-image-users-"));
  try{
   build(base,row.roots);
   const image=join(base,cases.image),roots=row.roots.map(root=>join(base,root.name)),found=dependencyImageSnapshotLinksV1(image,roots).map(user=>user.path.slice(base.length+1,-"/node_modules".length));
   const oracle=spawnSync("python3",["-I","-c","import json,os,sys\nimage,roots=json.loads(sys.stdin.read())\nout=[]\nfor r in roots:\n  l=os.path.join(r,'node_modules')\n  if os.path.islink(l) and (os.path.normpath(os.path.join(os.path.dirname(l),os.readlink(l)))+'/').startswith(image+'/'):out.append(r)\nprint(json.dumps(out))"],{input:JSON.stringify([resolve(image),roots]),encoding:"utf8"});
   expect(oracle.status).toBe(0);
   expect(found.map(path=>join(base,path))).toEqual(JSON.parse(oracle.stdout));
   expect(found,row.id).toEqual(row.users);
   const reason=dependencyImageUseReasonV1(dependencyImageSnapshotLinksV1(image,roots));
   if(row.reason===null)expect(reason).toBeUndefined();else expect(reason?.startsWith(row.reason)).toBe(true);
  }finally{rmSync(base,{recursive:true,force:true});}
 }
});

test("the users of an image are its recorded consumers plus the snapshot links of the checkout",()=>{
 const base=mkdtempSync(join(tmpdir(),"semio-image-users-")),home=join(base,"home"),workspace=join(base,"w"),image=join(workspace,".cache","b","d");
 try{
  mkdirSync(join(image,"m","j","0123456789abcdef0123"),{recursive:true});mkdirSync(join(workspace,".cache","b","d","m","consumer"),{recursive:true});writeFileSync(join(image,"m","consumer","a.consumer.json"),"{}");
  const kinds=dependencyImageUsersV1(workspace,image,{},home,()=>true).map(user=>user.kind).sort();
  expect(kinds).toEqual(["consumer","generation"]);
  expect(dependencyImageSnapshotRootsV1(workspace,{},home)).toEqual([]);
  expect(existsSync(image)).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});
