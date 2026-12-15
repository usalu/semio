import {hermeticScratchRootV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {expect, test} from "bun:test";
import {constants, copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {copyLinkedComponentV1} from "../🟦️.ts";

for (const mode of ["native", "portable"] as const) test(`linked component ${mode} copy preserves bytes, independence and exclusive creation`, () => {
 const root=mkdtempSync(join(hermeticScratchRootV1("native-build")!,"linked-copy-")),source=join(root,"source"),target=join(root,"target");
 try {
  const original=Buffer.from(fixture.sourceHex,"hex"),replacement=Buffer.from(fixture.replacementHex,"hex"),existing=Buffer.from(fixture.existingHex,"hex");
  writeFileSync(source,original);let flags=0;
  const copy=(from:string,to:string,options:number)=>{flags=options;copyFileSync(from,to,mode==="portable"?constants.COPYFILE_EXCL:options);};
  copyLinkedComponentV1(source,target,copy);
  expect(flags).toBe(constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);
  expect(readFileSync(target)).toEqual(original);
  writeFileSync(source,replacement);
  expect(readFileSync(target)).toEqual(original);
  writeFileSync(target,existing);
  expect(()=>copyLinkedComponentV1(source,target,copy)).toThrow();
  expect(readFileSync(target)).toEqual(existing);
 } finally {rmSync(root,{recursive:true,force:true});}
});
