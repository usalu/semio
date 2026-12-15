/** 🚧️ Contract: nothing mounts over, or writes below, a bare mount point. A directory on the same device as its parent is a fake unmounted mount point.
 * @see ../../🟦️.ts
 * @see ./🔣️.json */
import {hermeticScratchRootV1} from "../../../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {nativeImageMountPointMountedV1,requireNativeImageMountPointBareV1,requireNativeImageMountedV1} from "../../🟦️.ts";
import {createCasStoreV1} from "../../../../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts";
import vectors from "./🔣️.json";

const scratch=()=>mkdtempSync(join(hermeticScratchRootV1("native-build")??tmpdir(),"semio-bare-"));

test("every vector: a fake unmounted directory refuses an attach only when it holds entries, and always refuses a write",()=>{
 const base=scratch();
 try{
  for(const row of vectors){
   const mount=join(base,row.id);
   if(row.entries!==null){mkdirSync(mount);for(const name of row.entries)writeFileSync(join(mount,name),"x");}
   expect(nativeImageMountPointMountedV1(mount),row.id).toBe(false);
   if(row.attachRefused){
    let message="";try{requireNativeImageMountPointBareV1(mount);}catch(error){message=String((error as Error).message);}
    expect(message,row.id).not.toBe("");
    for(const name of row.entries!)expect(message,row.id).toContain(name);
    expect(message,row.id).toContain("storage.mount-point-holds-stray-entries");
   }else expect(()=>requireNativeImageMountPointBareV1(mount),row.id).not.toThrow();
   expect(()=>requireNativeImageMountedV1(mount),row.id).toThrow();
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a directory on another device than its parent counts as mounted and passes both checks",()=>{
 expect(nativeImageMountPointMountedV1("/dev")).toBe(true);
 expect(()=>requireNativeImageMountedV1("/dev")).not.toThrow();
 expect(()=>requireNativeImageMountPointBareV1("/dev")).not.toThrow();
});

test("the object store refuses to open at a root whose image exists but is not mounted",()=>{
 if(process.platform!=="darwin")return;
 const base=scratch();
 try{
  const root=join(base,"cas");mkdirSync(root);
  expect(()=>createCasStoreV1({root})).not.toThrow();
  writeFileSync(root+".dmg","");
  expect(()=>createCasStoreV1({root})).toThrow();
  expect(existsSync(join(root,"v1"))).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});
