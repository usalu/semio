/** 🛤️ Contract: the roots a lane's facts may have been recorded under are every other lane folder beside it and the live checkout, and a text recorded under one of them is read under the lane after teaching them, equal to an independent CPython model.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {spawnSync} from "node:child_process";
import {formerRootsV1,forgetFormerRootsV1,rebaseTextV1} from "../../../👁️observation/🏚️relocation/🟨️.mjs";
import {snapshotLaneRootsV1,teachSnapshotLaneRootsV1} from "../🟦️.ts";
import fixture from "./🔣️.json";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

test("the former roots of a lane are the other lane folders and the live checkout, and rebasing equals an independent model",()=>{
 const base=mkdtempSync(join(tmpdir(),"lane-roots-"));
 try{
  for(const name of fixture.lanes)fixture.files.includes(name)?writeFileSync(join(base,name),""):mkdirSync(join(base,name));
  const lane=join(base,fixture.current),live=join(base,"..",fixture.live),roots=snapshotLaneRootsV1(lane,live);
  const model=spawnSync(requireTestToolV1("python"),["-I",join(dirname(fileURLToPath(import.meta.url)),"🐍️.py")],{input:JSON.stringify({...fixture,base,liveRoot:join(base,"..",fixture.live)}),encoding:"utf8"});
  expect(model.stderr).toBe("");
  const expected=JSON.parse(model.stdout) as {roots:string[];rebased:string[]};
  expect(roots).toEqual(expected.roots);
  expect(roots).not.toContain(lane);
  forgetFormerRootsV1();
  try{
   expect(teachSnapshotLaneRootsV1(lane,live)).toBeGreaterThan(0);
   expect(formerRootsV1().every(([,target])=>target===lane)).toBe(true);
   const texts=fixture.texts.map(text=>text.replace("{lane}",expected.roots[0]!).replace("{other}",expected.roots[1]!));
   expect(texts.map(rebaseTextV1)).toEqual(expected.rebased);
  }finally{forgetFormerRootsV1();}
 }finally{rmSync(base,{recursive:true,force:true});}
});
