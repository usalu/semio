import fs from "node:fs";import path from "node:path";import {createTwoFilesPatch} from "diff";import assert from "node:assert/strict";
const ticket=import.meta.dirname,generated=path.join(ticket,"🗑️generated"),stage=path.join(generated,"bim-ifc-stair-flight-patch");
const sha=(x)=>Bun.SHA256.hash(x,"hex"),review=fs.readFileSync(path.join(generated,"bim-release-review-r09-ifc-8a41813b90fc1fa91f48.json"));assert.equal(sha(review),"8a41813b90fc1fa91f487f732f407e871632ad31ae21addb0ab97b98c53aa6d0");
const r=JSON.parse(review),receipt=JSON.parse(fs.readFileSync(path.join(generated,"bim-candidate-source-1625.json")));
const prefix="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/",paths=[prefix+"🚪️io/📥️import/🏗️ifc/🪜️circulation/🦀️.rs",prefix+"🚪️io/📤️export/🗒️notes/🦀️.rs"];
assert.ok(!r.changes.some(x=>x.path===paths[0]));
const notesRow=r.changes.find(x=>x.path===paths[1]);assert.equal(notesRow.after,"51774b0746479b81b94f03229b5f8fd69923a2c880355729aa3eba57c1e0fe49");
const pre=[fs.readFileSync(path.join(receipt.root,paths[0]),"utf8"),fs.readFileSync(path.join(generated,"sheet-objects",notesRow.after),"utf8")];assert.equal(sha(pre[1]),notesRow.after);
const old='        let Some(stair) = recorded.map(|stair| Stair { storey: storey.clone(), ..stair }).or_else(|| foreign_stair(i, instance.id, args, &storey)) else {';
const neu=`        if recorded.is_none() && i.doc.index.parts.get(&instance.id).is_some_and(|parts| parts.iter().filter(|part| i.doc.args(**part, "IFCSTAIRFLIGHT").is_some()).take(2).count() > 1) {
            i.skip("IFCSTAIR", &name, "unsupported-multi-flight-stair");
            continue;
        }
`+old;
assert.equal(pre[0].split(old).length,2);
const marker='    ("unsupported-roof-body",';
assert.equal(pre[1].split(marker).length,2);
const post=[pre[0].replace(old,neu),pre[1].replace(marker,'    ("unsupported-multi-flight-stair", "its multiple stair flights cannot be represented faithfully", "die mehreren Treppenläufe können nicht originalgetreu dargestellt werden"),\n'+marker)];
fs.mkdirSync(stage,{recursive:true});
const patch=paths.map((p,n)=>createTwoFilesPatch("a/"+p,"b/"+p,pre[n],post[n],"","")).join("");
const descriptor={schema:"semio.bim.source-patch-stage/v1",baseReviewSha256:sha(review),patchSha256:sha(patch),files:paths.map((p,n)=>({path:p,pre:sha(pre[n]),post:sha(post[n])}))};
fs.writeFileSync(path.join(stage,"input.patch"),patch);const data=JSON.stringify(descriptor,null,2)+"\n";fs.writeFileSync(path.join(stage,"patch-stage.json"),data);console.log(JSON.stringify({descriptorSha256:sha(data),...descriptor},null,2));
