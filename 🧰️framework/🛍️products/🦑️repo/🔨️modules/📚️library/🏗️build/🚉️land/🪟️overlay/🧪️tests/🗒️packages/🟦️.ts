import {expect,test} from "bun:test";
import {cpSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readlinkSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landPackageFoldersV1,landRelinkDependenciesV1} from "../../🟦️.ts";

const put=(root:string,path:string,text:string="{}")=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const link=(root:string,path:string,target:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});rmSync(join(root,path),{force:true});symlinkSync(target,join(root,path));};
const links=(root:string,folder:string=""):string[]=>readdirSync(join(root,folder),{withFileTypes:true}).flatMap(entry=>{const path=folder?folder+"/"+entry.name:entry.name;return entry.isSymbolicLink()?[path+" -> "+readlinkSync(join(root,path))]:entry.isDirectory()?links(root,path):[];}).sort();

test("a relink of the listed package folders makes the same links as a walk of the whole overlay, after packages were added, removed and renamed and a generation was retired",()=>{
 const directory=mkdtempSync(join(tmpdir(),"land-packages-"));
 try{
  const live=join(directory,"live"),listed=join(directory,"listed"),generations=join(directory,"generations");
  for(const name of ["one","two","three","four","five"])mkdirSync(join(generations,name),{recursive:true});
  for(const [folder,generation] of [["lib/kept","one"],["lib/gone","two"],["lib/moved/deep","three"],["lib/retired","four"]] as const){put(live,folder+"/package.json");link(live,folder+"/node_modules",join(generations,generation));}
  put(live,"lib/plain/code.ts","x");
  cpSync(live,listed,{recursive:true,verbatimSymlinks:true,filter:source=>!source.endsWith("node_modules")});
  const seen=new Set<string>();
  landRelinkDependenciesV1(live,listed,()=>{},undefined,undefined,undefined,folder=>{seen.add(folder);});
  const walked=join(directory,"walked");cpSync(listed,walked,{recursive:true,verbatimSymlinks:true});
  expect(links(listed).length).toBe(4);
  const change=(root:string)=>{
   put(root,"lib/added/nested/package.json");rmSync(join(root,"lib/gone"),{recursive:true});renameSync(join(root,"lib/moved"),join(root,"lib/renamed"));put(root,"lib/plain/package.json");
  };
  change(live);change(listed);change(walked);
  link(live,"lib/added/nested/node_modules",join(generations,"five"));link(live,"lib/plain/node_modules",join(generations,"five"));link(live,"lib/retired/node_modules",join(generations,"five"));rmSync(join(generations,"four"),{recursive:true});
  const rows=[["a",1,"lib/added"],["r",1,"lib/gone"],["n",1,"lib/moved"],["n",1,"lib/renamed"],["a",0,"lib/plain/package.json"]] as const;
  const folders=landPackageFoldersV1(listed,[...seen],rows),next=new Set<string>();
  expect(folders).toContain("lib/added/nested");expect(folders).toContain("lib/renamed/deep");expect(folders).not.toContain("lib/kept/src");
  landRelinkDependenciesV1(live,listed,()=>{},folders,undefined,undefined,folder=>{next.add(folder);});
  landRelinkDependenciesV1(live,walked);
  expect(links(listed)).toEqual(links(walked));
  expect(links(listed).length).toBe(5);
  expect([...next]).not.toContain("lib/gone");expect([...next]).not.toContain("lib/moved/deep");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
