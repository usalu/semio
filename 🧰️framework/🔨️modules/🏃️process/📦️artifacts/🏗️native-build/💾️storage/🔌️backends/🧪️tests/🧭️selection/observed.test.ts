import {expect,test} from "bun:test";
import {mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeStorageAnchorsV1,nativeStorageBackendOfDirectoryV1} from "../../📋️contract/🟦️.ts";

test("one backing file is one anchor and two distinct backings resolve deterministically",()=>{
 const dir=mkdtempSync(join(tmpdir(),"anchors-"));
 try{
  writeFileSync(join(dir,"fixed.dmg"),"");
  expect(nativeStorageAnchorsV1(dir,"darwin")).toEqual(["mounted-image"]);
  expect(nativeStorageBackendOfDirectoryV1(dir,{platform:"darwin"}).id).toBe("mounted-image");
  writeFileSync(join(dir,"fixed.dir"),"");
  expect(nativeStorageAnchorsV1(dir,"darwin")).toEqual(["mounted-image","directory-partition"]);
  expect(nativeStorageBackendOfDirectoryV1(dir,{platform:"darwin"}).id).toBe("mounted-image");
  expect(nativeStorageBackendOfDirectoryV1(dir,{platform:"darwin",backend:"directory-partition"}).id).toBe("directory-partition");
 }finally{rmSync(dir,{recursive:true,force:true});}
});
