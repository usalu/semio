import assert from "node:assert/strict";
const fixture=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔬️unit/🖼️reference-and-pick-lane-laws/component-handoff.json").json();
const parent=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🦀️.rs").text();
const authority=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs").text();
assert.match(parent,/mod component_preview_handoff;/);
assert.match(authority,/Ok\(WorldInteractionStep::Pending\).*?!was_complete && job.complete && job.phase == WorldGumballPhase::Once/s);
assert.match(authority,/if let Some\(gesture\) = self.gumball.take\(\) \{\s*self.gumball_swallow = true;[^\n]*\n[^\n]*WorldGumballPhase::Skip\), retirement: Some\(WorldInteractionAuthorityStep::Complete\)/);
const code=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🧲️component-handoff/🦀️.rs").text();
const expr=code.match(/fn is_current\([^\n]*\{\n([\s\S]*?)\n    \}/)?.[1];
assert.ok(expr);
const replacements = {"self.expires":"previous.expires","self.selection_revision":"previous.selection","self.mesh":"previous.lease","self.mesh_version":"previous.version","self.model":"previous.model","selection_revision":"next.selection","mesh_version":"next.version","mesh":"next.lease","model":"next.model"};
const js=expr.trim().replace(/now\.is_some_and\(\|now\| now < self\.expires\)/,"now !== null && now < previous.expires").replace(/self\.(?:selection_revision|mesh_version|mesh|model)|\b(?:selection_revision|mesh_version|mesh|model)\b/g,(word,at,all)=>all[at-1]==="."?word:replacements[word]).replaceAll(" == "," === ");
const actual=new Function("previous","next","now","return "+js);
for(const value of fixture.cases){const merged={...fixture.binding,...value};const at=value.at===undefined?100:value.at; const independent=at!==null&&at<fixture.binding.expires&&JSON.stringify([merged.selection,merged.lease,merged.version,merged.model])===JSON.stringify([fixture.binding.selection,fixture.binding.lease,fixture.binding.version,fixture.binding.model]);assert.equal(independent,value.expected,value.id);assert.equal(actual(fixture.binding,merged,at),value.expected,value.id);}
console.log(fixture.cases.length+" component release handoff cases");