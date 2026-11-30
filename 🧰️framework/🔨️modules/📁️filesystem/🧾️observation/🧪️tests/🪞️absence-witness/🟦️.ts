/** 🪞️ A refused name lookup is an absent entry only when the live roster of the same descriptor agrees; the language-agnostic cases live in `🔣️.json`, the oracle below is the set membership every implementation must reproduce. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {settleRelativeAbsenceV1,withArtifactRelativeDirectoryV1} from "../../📁️descriptor/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("a refused lookup is settled by the roster of the same descriptor",async()=>{
  for(const row of fixture.cases){
    const roster=row.roster===null?()=>Promise.reject(Error("unreadable")):()=>Promise.resolve(new Set(row.roster));
    expect(await settleRelativeAbsenceV1(row.name,roster),row.id).toBe(row.absent);
    expect(row.roster===null?false:!row.roster.includes(row.name)).toBe(row.absent);
  }
});

test.skipIf(process.platform==="win32")("an absent entry of a real directory is null and a present one is observed",async()=>{
  const root=mkdtempSync(join(tmpdir(),"absence-witness-"));
  try{
    mkdirSync(join(root,"here"));
    await withArtifactRelativeDirectoryV1(root,()=>{},async directory=>{
      expect(await directory.entry(".reset.json")).toBeNull();
      expect((await directory.entry("here"))?.kind).toBe("directory");
    });
  }finally{rmSync(root,{recursive:true,force:true});}
});
