import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,lstatSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync,existsSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {chmodFileOnlyV1} from "../🟦️.ts";
import vectors from "../🧬️vectors.json" with {type:"json"};

const here=import.meta.dir;
const build=(kind:string,before:number):Readonly<{path:string;target:string;root:string}>=>{
 const root=mkdtempSync(join(tmpdir(),"file-mode-")),path=join(root,"subject"),target=kind.startsWith("link")?path+".t":path;
 if(kind==="file"){writeFileSync(path,"");chmodSync(path,before);}
 if(kind==="directory"){mkdirSync(path);chmodSync(path,before);}
 if(kind==="link-to-directory"){mkdirSync(target);chmodSync(target,before);symlinkSync(target,path);}
 if(kind==="link-to-file"){writeFileSync(target,"");chmodSync(target,before);symlinkSync(target,path);}
 return {path,target,root};
};

test("a mode is applied to a regular file only; a directory, a link and a missing path are left as they are",async()=>{
 for(const row of vectors.cases){
  const subject=build(row.kind,row.before);
  const changed=await chmodFileOnlyV1(subject.path,row.mode);
  const after=existsSync(subject.target)?statSync(subject.target).mode&0o7777:0;
  expect({kind:row.kind,changed,after}).toEqual({kind:row.kind,changed:row.changed,after:row.after});
  expect(lstatSync(subject.path,{throwIfNoEntry:false})?.isDirectory()===true&&row.kind==="directory"?(statSync(subject.path).mode&0o100)!==0:true).toBe(true);
  rmSync(subject.root,{recursive:true,force:true});
 }
});

test("an independent python oracle gives the same verdict for every vector",async()=>{
 const run=spawnSync("python3",["-I",join(here,"..","🐍️.py"),join(here,"..","🧬️vectors.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row=>({changed:row.changed,after:row.after})));
});

test("the sites that used to chmod any path to 0o666 go through the guard",async()=>{
 const base=join(here,"..","..");
 for(const file of ["🔁️replica/🛬️materialise/🟦️.ts","🔁️replica/🧱️consolidate/🟦️.ts","📒️journal/🟦️.ts"]){
  const text=await Bun.file(join(base,file)).text();
  expect(text.match(/\bchmod\([^)]*0o666\)/gu)??[],file).toEqual([]);
 }
});
