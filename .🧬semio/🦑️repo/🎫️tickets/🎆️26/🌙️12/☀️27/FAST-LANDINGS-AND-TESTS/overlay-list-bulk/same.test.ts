import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {landBulkFolderV1,landStatFolderV1,type LandFolderListV1} from "./list.ts";

const walk=(list:LandFolderListV1,root:string)=>{const stack=[""],found:[string,boolean,number][]=[];while(stack.length){const folder=stack.pop()!;for(const entry of list(join(root,folder))!){const path=folder+"/"+entry.name;found.push([path,entry.folder,Math.round(entry.changed!*100)]);if(entry.folder)stack.push(path);}}return found.sort((a,b)=>a[0]<b[0]?-1:1);};

test.if(process.platform==="darwin")("the bulk listing names the same entries with the same kinds and change times as readdir and lstat",()=>{
 const root=mkdtempSync(join(tmpdir(),"bulk-"));
 try{
  mkdirSync(join(root,"🧰️folder/inner"),{recursive:true});writeFileSync(join(root,"🧰️folder/inner/e\u0301-combining.txt"),"x");writeFileSync(join(root,"caf\u00e9"),"y");
  symlinkSync("🧰️folder",join(root,"link-to-folder"));symlinkSync("nowhere",join(root,"dangling"));
  for(let index=0;index<400;index++)writeFileSync(join(root,"🧰️folder/file-"+index+"-🙂"),"");
  const restored=join(root,"caf\u00e9"),before=statSync(restored);writeFileSync(restored,"z");utimesSync(restored,before.atime,before.mtime);
  const expected=walk(landStatFolderV1,root);
  expect(walk(landBulkFolderV1,root)).toEqual(expected);
  expect(walk(path=>landBulkFolderV1(path,512),root)).toEqual(expected);
  expect(expected.length).toBeGreaterThan(400);
  expect(landBulkFolderV1(join(root,"missing"))).toBeUndefined();
  expect(landBulkFolderV1(join(root,"link-to-folder"))).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
