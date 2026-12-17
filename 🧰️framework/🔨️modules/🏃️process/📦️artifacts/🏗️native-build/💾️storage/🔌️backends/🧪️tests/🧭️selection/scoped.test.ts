import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeStorageBackendOfDirectoryV1,withNativeStorageSelectionAtV1,withNativeStorageSelectionV1} from "../../📋️contract/🟦️.ts";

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
