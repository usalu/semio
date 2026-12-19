import {expect,test} from "bun:test";
import {chmodSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {hermeticScratchRootV1} from "../../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {testPythonV1} from "../../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import {activateNativeDirectoryV1,allocateNativeDirectoryV1,nativeDirectoryAnchorBytesV1,nativeDirectoryHoldsPlaceholderV1,nativeDirectoryPlaceholderLostV1,observeNativeDirectoryStateV1,readNativeDirectoryAnchorFileV1} from "../../🟦️.ts";
import vectors from "./placeholder.json";

/** 🪪️ The placeholder identity is the inode and file type on the device of the partition: a renumbered device or drifted permission bits heal in place, a replaced directory is lost with a precise refusal. */
const scratch=()=>{const root=hermeticScratchRootV1("native-build"),base=root?resolve(root):tmpdir();mkdirSync(base,{recursive:true});return mkdtempSync(join(base,"dir-"));};
const partition=(base:string)=>{const directory=join(base,"p");mkdirSync(join(directory,"m"),{recursive:true});allocateNativeDirectoryV1({directory,filesystemBytes:33554432,maximumPhysicalBytes:34603008},()=>true);return directory;};

test("the placeholder decision agrees with the Python oracle on every vector",()=>{
 const python=testPythonV1();if(!python)throw Error("Python required");
 const run=Bun.spawnSync([python,"-I",resolve(import.meta.dir,"placeholder.py"),resolve(import.meta.dir,"placeholder.json")],{stdout:"pipe",stderr:"pipe"});
 expect(run.stderr.toString()).toBe("");expect(JSON.parse(run.stdout.toString())).toEqual(vectors.map(row=>row.holds));
 for(const row of vectors)expect(nativeDirectoryHoldsPlaceholderV1(row.row,row.held,row.home),row.id).toBe(row.holds);
});

test("a partition heals in place from drifted permission bits and a renumbered device and refuses a replaced placeholder precisely",()=>{
 const base=scratch();try{
  const directory=partition(base);expect(observeNativeDirectoryStateV1(directory)).toBe("inactive");
  chmodSync(join(directory,"m"),0o700);expect(observeNativeDirectoryStateV1(directory)).toBe("inactive");expect(nativeDirectoryPlaceholderLostV1(directory)).toBe(false);
  const anchor=readNativeDirectoryAnchorFileV1(directory);
  writeFileSync(join(directory,"fixed.dir"),nativeDirectoryAnchorBytesV1({...anchor,underlying:{...anchor.underlying,dev:"1"}}));
  expect(observeNativeDirectoryStateV1(directory)).toBe("inactive");activateNativeDirectoryV1(directory);expect(observeNativeDirectoryStateV1(directory)).toBe("attached");
  renameSync(join(directory,"v"),join(directory,"v.held"));renameSync(join(directory,"m"),join(directory,"m.held"));mkdirSync(join(directory,"m"));mkdirSync(join(directory,"v"));
  let refusal:unknown;try{observeNativeDirectoryStateV1(directory);}catch(error){refusal=error;}
  expect((refusal as {key?:string}).key).toBe("native-build.storage.directory-partition-placeholder-lost");expect((refusal as {values?:unknown}).values).toEqual({directory});
  expect(nativeDirectoryPlaceholderLostV1(directory)).toBe(true);
  expect(lstatSync(join(directory,"v.held")).isDirectory()).toBe(true);expect(readFileSync(join(directory,"fixed.dir"),"utf8").length).toBeGreaterThan(0);
 }finally{rmSync(base,{recursive:true,force:true});}
});
