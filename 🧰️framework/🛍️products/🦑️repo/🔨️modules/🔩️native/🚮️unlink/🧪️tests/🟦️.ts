/** 🚮️ Contract: a leaf is unlinked (a link never through its target), a missing leaf is a success and a directory is refused and kept.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {unlinkOwnedLeafV1} from "../🟦️.ts";

test("files and links go, the target of a link stays, a missing leaf and a directory are handled",async()=>{
 const root=mkdtempSync(join(tmpdir(),"unlink-"));
 try{
  const file=join(root,"f"),link=join(root,"l"),directory=join(root,"d");
  writeFileSync(file,"x");symlinkSync(file,link);mkdirSync(directory);
  await unlinkOwnedLeafV1(link);expect(existsSync(link)).toBe(false);expect(existsSync(file)).toBe(true);
  await unlinkOwnedLeafV1(file);expect(existsSync(file)).toBe(false);
  await unlinkOwnedLeafV1(file);
  await expect(unlinkOwnedLeafV1(directory)).rejects.toMatchObject({code:"EISDIR"});expect(existsSync(directory)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});