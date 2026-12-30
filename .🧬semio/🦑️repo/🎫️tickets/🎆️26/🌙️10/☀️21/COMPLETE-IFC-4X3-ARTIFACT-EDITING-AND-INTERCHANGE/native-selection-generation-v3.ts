import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,writeFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import pins from "./native-selection-generation-pins.json";
const diff:typeof import("diff")=createRequire(import.meta.url)("diff"),sha=(s:string)=>createHash("sha256").update(s).digest("hex"),dir=import.meta.dirname;
const oldPatch=await readFile(resolve(dir,"native-selection-generation.patch"),"utf8");assert.equal(sha(oldPatch),"db4b284dd34ae1a652ac86376dc9aca1f20f68eab8326be4791b4c0d8753ec72");
const rows: {path:string;before:string;after:string}[]=[];
for(const part of diff.parsePatch(oldPatch)){
 const path=part.oldFileName!.slice(2),before=await readFile(resolve(path),"utf8");assert.equal(sha(before),(pins as Record<string,string>)[path]);let after=diff.applyPatch(before,part);assert.equal(typeof after,"string");
 if(path.includes("interaction-hover-and-select-laws")){
  const marker="    #[semio_framework_async_macros::async_test]\n    async fn selection_authority_rejects_away_and_back_with_identical_text()",start=(after as string).indexOf(marker),end=(after as string).indexOf("    /// 🧪 Empty-target `interactionSelect`",start);assert.ok(start>=0&&end>start);
  after=(after as string).slice(0,start)+await readFile(resolve(dir,"native-selection-generation-owner-test.rs"),"utf8")+"\n"+(after as string).slice(end);
 }
 rows.push({path,before,after:after as string});
}
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏪️stores/📥️staging/🖼️render/🦀️.rs",before=await readFile(resolve(path),"utf8");let after=before;
function rep(a:string,b:string){assert.equal(after.split(a).length,2,a);after=after.replace(a,b);}
rep("        let mut state = match stores.interaction_store.snapshot() {","        let state = match stores.interaction_store.snapshot() {");
rep("        };\n        if let Some(overlay) = &self.interaction_leftover_selection {",`        };
        self.selection_snapshot_with_overlay(state)
    }

    /// 🪪️ A failed persisted read cannot authorize a selected-node witness.
    #[doc(hidden)]
    pub fn try_interaction_selection_snapshot(&self, stores: &InstanceStores<A>) -> Option<protocol::InteractionState> {
        let state = stores.interaction_store.snapshot().ok()?;
        Some(self.selection_snapshot_with_overlay(state))
    }

    fn selection_snapshot_with_overlay(&self, mut state: protocol::InteractionState) -> protocol::InteractionState {
        if let Some(overlay) = &self.interaction_leftover_selection {`);
rows.push({path,before,after});assert.equal(rows.length,5);
const patch=rows.map(({path,before,after})=>diff.createTwoFilesPatch("a/"+path,"b/"+path,before,after,"","")).join("");
const plan=JSON.stringify({version:1,changes:rows.map(({path,before,after})=>({file:path,from:sha(before),to:sha(after),bytes:Buffer.byteLength(after)}))},null,2)+"\n";
await writeFile(resolve(dir,"native-selection-generation-v3.patch"),patch,{flag:"wx"});await writeFile(resolve(dir,"native-selection-generation-v3-plan.json"),plan,{flag:"wx"});
console.log(JSON.stringify({files:rows.length,patch:sha(patch),plan:sha(plan)}));
