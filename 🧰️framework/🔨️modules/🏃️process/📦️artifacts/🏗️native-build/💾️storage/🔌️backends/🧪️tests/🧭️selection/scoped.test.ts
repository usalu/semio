import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeStorageBackendOfDirectoryV1,nativeStorageDispatchKeyAtV1,withNativeStorageSelectionAtV1,withNativeStorageSelectionV1} from "../../📋️contract/🟦️.ts";
import cases from "./scoped.json" with {type:"json"};

test("a selection scoped to a directory never reaches the backing of another directory",()=>{
 const root=mkdtempSync(join(tmpdir(),"scoped-")),own=join(root,"own"),other=join(root,"other");
 try{
  for(const [dir,file] of [[own,"fixed.dmg"],[other,"fixed.dir"]] as const){rmSync(dir,{recursive:true,force:true});mkdirSync(dir);writeFileSync(join(dir,file),"");}
  const selection={platform:"darwin",backend:"mounted-image",require:[]};
  withNativeStorageSelectionAtV1([own],selection,()=>{
   expect(nativeStorageBackendOfDirectoryV1(own).id).toBe("mounted-image");
   expect(nativeStorageBackendOfDirectoryV1(join(own,"child"),{}).id).toBe("mounted-image");
   expect(nativeStorageBackendOfDirectoryV1(other).id).toBe("directory-partition");
  });
  withNativeStorageSelectionV1(selection,()=>{expect(()=>nativeStorageBackendOfDirectoryV1(other)).toThrow("belongs to another backend");});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("directory scopes isolate concurrent work and nested overrides",async()=>{
 const root=join(tmpdir(),"semio-selection-scope"),own=join(root,"own"),nested=join(own,"nested"),sibling=join(root,"own-other"),db=new Database(":memory:");
 try{
  const run=(platform:"linux"|"win32")=>withNativeStorageSelectionAtV1([own],{platform,backend:"directory-partition"},async()=>{
   await new Promise(resolve=>setImmediate(resolve));
   return cases.map(row=>{const path=row.path==="own"?own:row.path==="nested"?nested:sibling;return row.path==="nested"?withNativeStorageSelectionAtV1([nested],{platform:"linux"},()=>nativeStorageDispatchKeyAtV1(path)):nativeStorageDispatchKeyAtV1(path,"outside"===row.path?"linux":undefined);});
  });
  const actual=await Promise.all([run("linux"),run("win32")]);
  for(const [index,platform] of ["linux","win32"].entries())for(const [i,row] of cases.entries()){
   const oracle=db.query<{value:string},[string,string]>("select case when ?1='own' then ?2 else 'linux' end value").get(row.path,platform)!;
   expect(actual[index]![i]).toBe(oracle.value);
  }
  expect(()=>withNativeStorageSelectionAtV1(["relative"],{},()=>{})).toThrow("Absolute native storage selection directories required");
 }finally{db.close();}
});
