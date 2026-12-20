import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {linkSync, lstatSync, mkdirSync, mkdtempSync, renameSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryCommittedDarwinCompilerLaneV1} from "../⚓️active.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1} from "../../🌱️birth/🧾️receipt/🟦️.ts";
import cases from "./committed-files.json";

test.each(cases)("$name", row => {
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"a"));
 const parent=join(root,"p"),child=join(root,"c"),receipt=join(child,DARWIN_RUST_SUBSTRATE_RECEIPT_V1.receipt);
 const db=new Database(":memory:");
 try{
  mkdirSync(parent);mkdirSync(child);
  const files=[join(parent,"image.json"),join(parent,"fixed.dmg"),join(child,"image.json"),join(child,"fixed.dmg"),receipt];
  for(const path of files)writeFileSync(path,"test");
  if(row.fault==="missing")rmSync(receipt);
  if(row.fault==="directory"){rmSync(receipt);mkdirSync(receipt);}
  if(row.fault==="hardlink")linkSync(files[2]!,join(root,"linked"));
  if(row.fault==="file-symlink"){rmSync(receipt);if(process.platform==="win32")symlinkSync(parent,receipt,"junction");else symlinkSync(files[0]!,receipt);}
  if(row.fault==="directory-symlink"){const alias=join(root,"other");renameSync(child,alias);symlinkSync(alias,child,process.platform==="win32"?"junction":"dir");}
  const geometry={leaseDirectory:root,filesystemBytes:1,maximumPhysicalBytes:2};
  const placement={parent:{directory:parent,...geometry},child:{directory:child,...geometry},childKey:"test",fence:root,root:join(child,"m"),maximumWorkspaceBytes:1,maximumArtifactBytes:1};
  const rows=[parent,child,...files].map((path,i)=>{
   const stat=lstatSync(path,{throwIfNoEntry:false});
   return {type:stat?.isDirectory()?"d":stat?.isFile()?"f":"other",expected:i<2?"d":"f",links:stat?.nlink};
  });
  const result=db.query("select count(*)=0 usable from json_each(?) where json_extract(value,'$.type') != json_extract(value,'$.expected') or (json_extract(value,'$.expected')='f' and json_extract(value,'$.links')!=1)").get(JSON.stringify(rows)) as {usable:number};
  expect(Boolean(result.usable)).toBe(row.usable);
  expect(repositoryCommittedDarwinCompilerLaneV1(placement)).toBe(row.usable);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
