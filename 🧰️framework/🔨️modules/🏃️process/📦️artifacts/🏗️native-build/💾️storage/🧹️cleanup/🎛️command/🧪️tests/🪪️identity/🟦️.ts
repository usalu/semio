/** 🪪️ Contract: an identity mismatch names the path with the expected and the found facts, so the next failure of a created Native image is diagnosable. */
import {expect,test} from "bun:test";
import {lstatSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeIdentityMismatchV1} from "../../🟦️.ts";

test("a matching file passes; a changed size, a symbolic link and a wrong kind name the path, expected and found facts",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-identity-"));
 try{
  const file=join(root,"fixed.dmg");writeFileSync(file,"abc");
  const row=lstatSync(file),identity={dev:row.dev,ino:row.ino,size:row.size,mode:row.mode};
  expect(nativeIdentityMismatchV1(file,identity,false,row)).toBeUndefined();
  const grown=nativeIdentityMismatchV1(file,{...identity,size:1},false,row);
  expect(grown).toContain("Exact created Native physical identity required");
  expect(JSON.parse(grown!.slice(grown!.indexOf("{")))).toEqual({path:file,directory:false,expected:{dev:row.dev,ino:row.ino,size:1},found:{symbolicLink:false,directory:false,file:true,dev:row.dev,ino:row.ino,nlink:1,size:3}});
  const link=join(root,"link");symlinkSync(file,link);
  expect(nativeIdentityMismatchV1(link,identity,false,lstatSync(link))).toContain('"symbolicLink":true');
  expect(nativeIdentityMismatchV1(root,identity,true,lstatSync(root))).toContain(root.replaceAll("\\","\\\\"));
 }finally{rmSync(root,{recursive:true,force:true});}
});
