import assert from "node:assert/strict";
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts";
const before=await Bun.file(path).text();
const old=`      const recovered=await withExistingRepositoryGraphStoreV1(this.repoRoot,this.invocation,control,async()=>true);
      if (recovered!==true) throw refuseDevV1("invalid","dev.existing-graph-recovery-required");`;
const replacement=`      const {withRepositoryCommandDiagnosticsV1}=await import("../../🏗️build/⌨️command/📥️context/🟦️.ts");
      let recovered=false;
      await withRepositoryCommandDiagnosticsV1(this.repoRoot,this.invocation,control,async phase=>{
        recovered=await withExistingRepositoryGraphStoreV1(this.repoRoot,this.invocation,phase,async()=>true)===true;
      },{diagnostics:false});
      if (!recovered) throw refuseDevV1("invalid","dev.existing-graph-recovery-required");`;
assert.equal(before.split(old).length,2,"graph recovery custody anchor");const after=before.replace(old,()=>replacement);new Bun.Transpiler({loader:"ts"}).transformSync(after);
export const plannedEdits=[[path,before,after]];
console.log("Existing managed command lease custody staged around graph recovery; parsed and anchored.");
