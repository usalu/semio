import {expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,readlinkSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative,resolve} from "node:path";
import {landBindDependenciesV1,landDependencyFoldersV1,landRelinkDependenciesV1} from "../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const write=(path:string):void=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"x");};

test("the folders of a closure",()=>{
 expect([...landDependencyFoldersV1(cases.folders.paths)]).toEqual(cases.folders.expected);
});

/** 🔮️ The TypeScript linker reads the same cases; the named entries are where it still leads into the live tree. */
test.skipIf(process.platform==="win32")("the TypeScript linker agrees except where it reaches the live tree",()=>{
 const scratch=realpathSync(mkdtempSync(join(tmpdir(),"lane-link-"))),root=join(scratch,"live"),lane=join(scratch,"lane");
 try{
  cases.live.files.forEach(path=>write(join(root,path)));
  cases.live.external.forEach(path=>write(join(scratch,path)));
  cases.lane.forEach(path=>write(join(lane,path)));
  for(const [at,kind,to] of cases.live.links){
   const from=join(root,at!);mkdirSync(dirname(from),{recursive:true});
   symlinkSync(kind==="external"?join(scratch,to!):kind==="absolute"?join(root,to!):relative(dirname(from),join(root,to!)),from);
  }
  landBindDependenciesV1(root,lane);
  landRelinkDependenciesV1(root,lane,()=>{},[...landDependencyFoldersV1(cases.lane)]);
  for(const [path,expected] of Object.entries(cases.expected as Record<string,readonly string[]|null>)){
   const at=join(lane,path);
   if(expected===null){expect([path,lstatSync(at,{throwIfNoEntry:false})]).toEqual([path,undefined]);continue;}
   const [kind,to]=expected,base=kind==="lane"?lane:kind==="external"?scratch:root,found=resolve(dirname(at),readlinkSync(at));
   expect([path,found]).toEqual([path,join(cases.typescriptDiffers.includes(path)?root:base,to!)]);
  }
 }finally{rmSync(scratch,{recursive:true,force:true});}
});
