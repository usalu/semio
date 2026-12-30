import {readFileSync} from "node:fs";
import assert from "node:assert/strict";
import Ajv from "ajv";
import {applyPatch,parsePatch} from "diff";
import fixture from "./e4-editor-gesture-test.fixture.json" with {type:"json"};
import schema from "./e4-editor-gesture-test.schema.json" with {type:"json"};
assert.ok(new Ajv({strict:false}).validate(schema,fixture));
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const original=readFileSync(base+"🧪️tests/🔬️unit/✏️direct-editing-laws/🦀️.rs","utf8");
assert.ok(original.includes(`fn ${fixture.test}(`));
for(const anchor of [...fixture.assertionAnchors,fixture.paidActionAnchor])assert.ok(original.includes(anchor),anchor);
const patches=parsePatch(readFileSync(import.meta.dir+"/e4-editor-gesture-test.patch","utf8"));
const assembled=new Map<string,string>();
for(const patch of patches){
 const path=patch.newFileName!.replace(/^b\//u,"");
 assert.notEqual(path,base+"🧪️tests/🔬️unit/✏️direct-editing-laws/🦀️.rs","original gesture law remains byte-identical");
 const prior=patch.oldFileName==="/dev/null"?"":readFileSync(path,"utf8"), next=applyPatch(prior,patch);
 assert.notEqual(next,false,path);assembled.set(path,next as string);
}
const unit=assembled.get(base+"🧪️tests/🔬️unit/🦀️.rs")!;
const target=assembled.get(base+"🧪️tests/✏️direct-editing-law/🦀️.rs")!;
const cargo=assembled.get(base+"📦️packages/🦀️rust/Cargo.toml")!;
const shared=assembled.get(base+"🧪️tests/🔧️mounted/🦀️.rs")!;
assert.ok(!unit.includes('include!("✏️direct-editing-laws/🦀️.rs")'));
assert.ok(target.includes('include!("../🔬️unit/✏️direct-editing-laws/🦀️.rs")'));
assert.ok(cargo.includes(`name = "${fixture.target}"`));
assert.ok(shared.includes("close_registered_fixture_app"));
assert.ok(shared.includes("new_app_with_registry_and_members"));
console.log(`PASS neutral paid gesture law relocation: ${fixture.assertionAnchors.length} preserved assertions`);
