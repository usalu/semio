/** 🧭️ Contract: a snapshot-only build builds its scheduler from, and observes only, its snapshot; the origin checkout (whose framework workspace differs from the cut) is never read for it. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {schedulerSelectedManifestV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️scheduler/🟦️.ts";
import {schedulerSourceRootV1} from "../🟦️.ts";

test("a snapshot-only build selects the scheduler manifest in its snapshot, whatever the origin framework manifest holds",()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"scheduler-root-")),origin=join(base,"origin"),cut=join(base,"cut");
 try{
  for(const [root,text] of [[origin,"[workspace]\nmembers=[\"live\"]\n"],[cut,"[workspace]\nmembers=[\"cut\"]\n"]] as const){mkdirSync(join(root,"🧰️framework"),{recursive:true});writeFileSync(join(root,"🧰️framework/Cargo.toml"),text);}
  const args=["build","--manifest-path","🧰️framework/Cargo.toml"];
  const snapshotOnly=schedulerSourceRootV1(origin,{sourceRoot:cut});
  expect(snapshotOnly).toBe(cut);
  expect(schedulerSelectedManifestV1(args,snapshotOnly)).toBe(join(cut,"🧰️framework/Cargo.toml"));
  expect(schedulerSourceRootV1(origin,{sourceRoot:cut,liveSourceOrigin:{workspace:origin}})).toBe(origin);
  expect(schedulerSourceRootV1(origin,{})).toBe(origin);
  expect(schedulerSelectedManifestV1(args,schedulerSourceRootV1(origin,{}))).toBe(join(origin,"🧰️framework/Cargo.toml"));
 }finally{rmSync(base,{recursive:true,force:true});}
});

