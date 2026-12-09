import {expect,test} from "bun:test";
import {lstatSync,mkdirSync,mkdtempSync,readdirSync,readlinkSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,isAbsolute,join,relative} from "node:path";
import {readLandPolicyV1} from "../../🟦️.ts";
import {landBindDependenciesV1,landCloneTreeV1,landDependencyFoldersV1,landRelinkDependenciesV1} from "../🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-bind-")));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const outside=(clone:string):string[]=>{
 const bad:string[]=[],walk=(directory:string)=>{
  for(const entry of readdirSync(directory,{withFileTypes:true})){
   const path=join(directory,entry.name);
   if(entry.isSymbolicLink()){const inside=relative(clone,realpathSync(path));if(inside.startsWith("..")||isAbsolute(inside))bad.push(path);}
   else if(entry.isDirectory())walk(path);
  }
 };
 walk(clone);return bad;
};

test("a land overlay binds its workspace packages with relative links, so a clone of the overlay stays inside itself (no link of the clone resolves into the overlay it was cloned from)",scratch(async directory=>{
 const root=join(directory,"live"),overlay=join(directory,"overlay"),clone=join(directory,"clone");
 put(join(root,"pkg/index.ts"),"export const a=1;\n");put(join(overlay,"pkg/index.ts"),"export const a=1;\n");
 mkdirSync(join(root,"node_modules/@semio-tech"),{recursive:true});
 mkdirSync(overlay,{recursive:true});
 symlinkSync(join(root,"pkg"),join(root,"node_modules/@semio-tech/pkg"),"junction");
 symlinkSync(join(root,"pkg"),join(root,"node_modules/alias"),"junction");
 landBindDependenciesV1(root,overlay,readLandPolicyV1());
 for(const link of ["node_modules/@semio-tech/pkg","node_modules/alias"]){
  const bound=join(overlay,link);
  expect(lstatSync(bound).isSymbolicLink()).toBe(true);expect(isAbsolute(readlinkSync(bound))).toBe(false);expect(realpathSync(bound)).toBe(join(overlay,"pkg"));
 }
 expect(outside(overlay)).toEqual([]);
 await landCloneTreeV1(overlay,clone);
 expect(realpathSync(join(clone,"node_modules/@semio-tech/pkg"))).toBe(join(clone,"pkg"));
 expect(outside(clone)).toEqual([]);
}));

test("a cloned lane never keeps a dangling dependency link nor misses one the live tree has",scratch(directory=>{
 if(process.platform==="win32")return;
 const live=join(directory,"live"),lane=join(directory,"lane"),image=join(directory,"image","node_modules");
 put(join(image,"ajv","index.js"),"ajv");
 for(const folder of ["","a","b","c","d"])put(join(live,folder,"package.json"),"{}"),put(join(lane,folder,"package.json"),"{}");
 for(const folder of ["","a","b","c"])symlinkSync(image,join(live,folder,"node_modules"));
 symlinkSync(join(directory,"retired","node_modules"),join(lane,"a","node_modules"));
 symlinkSync(join(directory,"retired","node_modules"),join(lane,"d","node_modules"));
 symlinkSync(image,join(lane,"b","node_modules"));
 const repaired=landRelinkDependenciesV1(live,lane);
 expect(repaired).toEqual(["a/node_modules","c/node_modules","d/node_modules","node_modules"]);
 for(const folder of ["","a","b","c"])expect(realpathSync(join(lane,folder,"node_modules"))).toBe(realpathSync(image));
 expect(lstatSync(join(lane,"d","node_modules"),{throwIfNoEntry:false})).toBeUndefined();
 expect(landRelinkDependenciesV1(live,lane)).toEqual([]);
}));

test("a relink limited to the package folders of the closure repairs exactly what the walk over every directory repairs, without entering the others",scratch(async directory=>{
 const paths=["a.ts","pkg/package.json","pkg/src/x.ts","deep/er/package.json","deep/er/y.ts","plain/z/w.ts","build/out/package.json","pkg/node_modules/q/package.json"];
 expect(landDependencyFoldersV1(paths)).toEqual(["","deep","deep/er","pkg","plain"]);
 const make=(name:string)=>{
  const live=join(directory,name,"live"),lane=join(directory,name,"lane");
  for(const path of paths.filter(path=>!path.includes("node_modules")))put(join(lane,path),"x");
  put(join(live,"package.json"),"{}");
  for(const folder of ["","pkg","deep/er","plain/z"]){mkdirSync(join(live,folder,"node_modules"),{recursive:true});}
  rmSync(join(live,"plain/z/node_modules"),{recursive:true});
  mkdirSync(join(directory,name,"gone"),{recursive:true});
  mkdirSync(join(lane,"deep"),{recursive:true});
  symlinkSync(join(directory,name,"gone"),join(lane,"deep/node_modules"),"junction");
  rmSync(join(directory,name,"gone"),{recursive:true});
  return {live,lane};
 };
 const full=make("full"),limited=make("limited");
 const walked=landRelinkDependenciesV1(full.live,full.lane),listed=landRelinkDependenciesV1(limited.live,limited.lane,()=>{},landDependencyFoldersV1(paths));
 expect(listed).toEqual(walked);
 expect(walked.length).toBeGreaterThan(0);
 const links=(root:string)=>["node_modules","pkg/node_modules","deep/er/node_modules","deep/node_modules","plain/z/node_modules"].map(path=>lstatSync(join(root,path),{throwIfNoEntry:false})?.isSymbolicLink()??null);
 expect(links(limited.lane)).toEqual(links(full.lane));
}));
