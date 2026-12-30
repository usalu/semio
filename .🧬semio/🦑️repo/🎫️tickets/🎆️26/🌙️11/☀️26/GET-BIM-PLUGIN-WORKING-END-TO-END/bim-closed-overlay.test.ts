import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync,mkdtempSync,rmSync,writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { landChangesetV1,landClosureIdentityV1,landLockGroupIdentityV1,landStageReceiptV1,readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import { stageClosedLockInputsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧺️batch-input/🟦️.ts";
import cases from "./bim-closed-overlay-vectors.json";

const digest = (value:string) => createHash("sha256").update(value).digest("hex");
const generated = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const sourcePath = "🧰️framework/interactive.ts";
const lockPath = "🧰️framework/Cargo.lock";
const pinPath = "🧰️framework/workspace.ts";

function writeStage(root:string,id:string,path:string,base:string|null,text:string,extra:object={}) {
  const dir=join(root,id), after=digest(text);
  mkdirSync(join(dir,"objects"),{recursive:true});
  writeFileSync(join(dir,"objects",after),text);
  writeFileSync(join(dir,"stage.json"),JSON.stringify({ version:1,id,lane:"bim",title:id,bases:{[path]:base},objects:{[path]:after},deletes:[],...extra }));
  return dir;
}

for(const [kind,accepted] of cases) test("read-only closed-lock assembly "+kind,async()=>{
  mkdirSync(generated,{recursive:true});
  const fixture=mkdtempSync(join(generated,"oc-"));
  try {
    const root=join(fixture,"r");
    mkdirSync(join(root,"🧰️framework"),{recursive:true});
    writeFileSync(join(root,sourcePath),kind==="stale-base"?"drift":"base");
    writeFileSync(join(root,pinPath),kind==="stale-pin"?"drift":"pinned");
    const source=writeStage(fixture,"source",sourcePath,digest("base"),"staged");
    const closure=landClosureIdentityV1([landChangesetV1(source)]);
    writeStage(fixture,"source",sourcePath,digest("base"),"staged",{closure});
    const group={closure,after:["source"],requires:{source:landStageReceiptV1(landChangesetV1(source))},sourcePins:{[pinPath]:digest("pinned")},manifestInventory:digest("[]")};
    const lock=writeStage(fixture,"locks",lockPath,null,"lock",group);
    const directories=[source,lock];
    const secondLockPath="🧰️framework/second/Cargo.lock";
    if(kind!=="complete-singleton") {
      const second=writeStage(fixture,"second",secondLockPath,null,"lock-two",group);
      const lockGroup={count:2,sha256:landLockGroupIdentityV1([lock,second].map(directory=>landChangesetV1(directory)))};
      writeStage(fixture,"locks",lockPath,null,"lock",{...group,lockGroup});
      writeStage(fixture,"second",secondLockPath,null,"lock-two",{...group,lockGroup});
      directories.push(second);
    }
    const followups: { directory:string; receipt:string }[]=[];
    if(kind.includes("followup")) {
      const path=kind==="lock-followup"?lockPath:sourcePath;
      const base=kind==="stale-followup"?"base":kind==="lock-followup"?"lock":"staged";
      const directory=writeStage(fixture,"next",path,digest(base),"followup");
      followups.push({directory,receipt:kind==="unbound-followup"?digest("unbound"):landStageReceiptV1(landChangesetV1(directory))});
    }
    const result=stageClosedLockInputsV1(root,{directories,followups},readLandPolicyV1());
    if(!accepted) {
      await expect(result).rejects.toThrow();
      return;
    }
    const {entries,bytes}=await result;
    const expected=[[sourcePath,digest("base"),digest(kind==="followup-chain"?"followup":"staged")],[lockPath,null,digest("lock")]];
    if(kind!=="complete-singleton")expected.push([secondLockPath,null,digest("lock-two")]);
    expect(entries.map(entry=>[entry.path,entry.base,entry.after])).toEqual(expected);
    for(const entry of entries)expect(createHash("sha256").update(bytes.get(entry.path)!).digest("hex")).toBe(entry.after!);
  } finally { rmSync(fixture,{recursive:true,force:true}); }
});
