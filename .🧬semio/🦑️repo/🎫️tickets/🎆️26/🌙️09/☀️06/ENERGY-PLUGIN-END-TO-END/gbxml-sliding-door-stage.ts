import { strict as assert } from "node:assert";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { SaxesParser } from "saxes";
import { createTwoFilesPatch, applyPatch } from "diff";
import { readPatchStageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import { readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌿️gbxml";
const paths = [base + "/🦀️.rs", base + "/🧪️tests/🔬️unit/🦀️.rs"];
const original = await Promise.all(paths.map(p => Bun.file(p).text()));
const marker = '        "SlidingDoor" => window_type.is_some(),\n';
assert.equal(original[0].split(marker).length, 2);
const owner = original[0].replace(marker, "");
const test = `
#[test]
fn sliding_doors_are_not_read_as_windows() {
    let (baseline, _) = decode_model(IMPERIAL).expect("window import");
    assert_eq!(baseline.fenestrations.len(), 1);
    let door = IMPERIAL.replacen("openingType=\\"FixedWindow\\"", "openingType=\\"SlidingDoor\\"", 1);
    for text in [door.clone(), door.replace(" windowTypeIdRef=\\"wt-1\\"", "")] {
        let (model, notices) = decode_model(&text).expect("door import");
        assert!(model.fenestrations.is_empty());
        let notice = notices.iter().find(|notice| notice.code.as_str() == "gbxml.opening.skipped" && crate::export::report::object_of(notice) == ("Opening", "South window")).expect("door loss notice");
        assert!(notice.text.en.contains("SlidingDoor") && notice.text.de.contains("SlidingDoor"));
        let receipt = deserialize_bytes(text.as_bytes()).expect("snapshot import");
        let warnings = crate::export::report::warnings(&receipt.notices);
        assert!(warnings.iter().any(|warning| warning.code.as_str() == "gbxml.opening.skipped" && warning.message.contains("South window") && warning.severity == semio_framework_diagnostic::Severity::Warning));
    }
}
`;
const updated = [owner, original[1] + test];
const hash = (s: string) => new Bun.CryptoHasher("sha256").update(s).digest("hex");
let patch = ""; const files = [];
for (let i=0;i<paths.length;i++) {
 const p=paths[i], a=original[i], b=updated[i];
 const d=createTwoFilesPatch("a/"+p,"b/"+p,a,b,"","",{context:3}).replace(/^={3,}\n/u, `diff --git a/${p} b/${p}\n`).replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");
 assert.equal(applyPatch(a,d,{fuzzFactor:0}),b); patch+=d;
 files.push({path:p,pre:hash(a),post:hash(b)});
}
const fixture=await Bun.file(base + "/🧪️tests/🧫️fixtures/imperial-two-rooms.xml").text();
const read=(xml:string)=>{const openings:any[]=[];const parser=new SaxesParser({xmlns:false}); parser.on("opentag", n=>{if(n.name==="Opening")openings.push(n.attributes)});parser.write(xml).close();return openings.map(o=>[o.id,o.openingType,o.windowTypeIdRef??null]);};
const originalFacts=read(fixture), doorFacts=read(fixture.replace('openingType="FixedWindow"','openingType="SlidingDoor"'));
assert.deepEqual(originalFacts,[["op-w","FixedWindow","wt-1"],["op-d","NonSlidingDoor",null]]);
assert.deepEqual(doorFacts,[["op-w","SlidingDoor","wt-1"],["op-d","NonSlidingDoor",null]]);
const classify=(rows:any[])=>({windows:rows.filter(r=>["FixedWindow","OperableWindow","FixedSkylight","OperableSkylight"].includes(r[1])).map(r=>r[0]),skipped:rows.filter(r=>["SlidingDoor","NonSlidingDoor"].includes(r[1])).map(r=>r[0])});
assert.deepEqual(classify(originalFacts),{windows:["op-w"],skipped:["op-d"]});assert.deepEqual(classify(doorFacts),{windows:[],skipped:["op-w","op-d"]});
const ticket=import.meta.dir; await writeFile(join(ticket,"gbxml-sliding-door.patch"),patch);
const dir=join(ticket,"🗑️generated","gbxml-sliding-door"); await mkdir(dir,{recursive:true});
await writeFile(join(dir,"refusal.patch"),patch);
await writeFile(join(dir,"patch-stage.json"),JSON.stringify({version:1,lane:"gbxml",patch:"refusal.patch",patchSha256:hash(patch),files},null,2)+"\n");
const staged=readPatchStageV1(process.cwd(),dir,readLandPolicyV1());assert.equal(staged.changeset.entries.length,2);staged.verify();
console.log(JSON.stringify({parser:"saxes",originalFacts,doorFacts,files,patchSha256:hash(patch),stage:dir}));
