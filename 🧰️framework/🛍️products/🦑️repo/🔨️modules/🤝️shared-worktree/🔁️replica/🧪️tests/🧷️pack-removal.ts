import {expect,test} from "bun:test";
import {chmodSync,lstatSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {removePackFileV1} from "../🧷️packgate/🟦️.ts";

test("pack removal preserves directory modes and symlink targets",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"pack-removal-"));
 try{
  const directory=join(root,"directory"),file=join(root,"file"),link=join(root,"link");
  mkdirSync(directory);chmodSync(directory,0o755);writeFileSync(file,"content");chmodSync(file,0o444);
  const mode=lstatSync(directory).mode;
  await expect(removePackFileV1(directory)).rejects.toThrow();
  expect(lstatSync(directory).mode).toBe(mode);
  if(process.platform!=="win32"){
   symlinkSync(directory,link);
   await removePackFileV1(link);
   expect(lstatSync(directory).mode).toBe(mode);
  }
  await removePackFileV1(file);
  await removePackFileV1(file);
 }finally{rmSync(root,{recursive:true,force:true});}
});
