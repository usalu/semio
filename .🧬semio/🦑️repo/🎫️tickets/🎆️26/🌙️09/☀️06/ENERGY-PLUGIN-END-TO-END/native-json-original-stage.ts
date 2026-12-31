import {strict as assert} from "node:assert";
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch,applyPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model",s=base+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/",test=s+"🧪️tests/🔬️bestest-load/🦀️.rs",manifest=s+"🧪️tests/📦️packages/🦀️rust/Cargo.toml",lock=base+"/Cargo.lock",files=[test,manifest,lock],old=new Map(files.map(p=>[p,readFileSync(p,"utf8")])),next=new Map(old);
const law=String.raw`
#[test]
fn native_json_original_source_resumes_and_cancels_the_energy_receiver() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_job_native_decode::OriginalNativeDecodePolicy;
    use semio_framework_pack_json::JsonReadLimits;
    use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose, OriginalJsonOutputOutcome, OriginalJsonOutputSource};
    use semio_framework_value::{retained_clone::RetainedCloneGrant, retirement::controlled::ControlledRetirement};
    fn clock() -> Option<u64> { Some(1) }
    let grant = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };
    let document = EnergyModelSnapshot::document_value(&semio_s_plugin_energy_engine_bestest::model("600").expect("case"));
    let wire = semio_framework_pack_json::to_json_string(&document);
    let expected = EnergyModelSnapshot::from_document(document).expect("direct");
    for cancel in [false, true] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), grant, clock, 100_000_000, 10_000_000);
        caller.retain_dispatch().expect("source dispatch");
        let limits = JsonReadLimits { maximum_bytes: wire.len(), maximum_allocation_bytes: grant.maximum_capacity_bytes, maximum_depth: 128, maximum_items: 1_000_000 };
        let mut source = OriginalJsonOutputSource::<EnergyModelSnapshot>::new(OriginalNativeDecodePolicy { maximum_owned_bytes: grant.maximum_capacity_bytes }, limits);
        let mut output = None;
        let mut receipts: Vec<ControlledRetirement<OriginalJsonOutputOutcome>> = Vec::new();
        let mut receive_turns = 0;
        for _ in 0..1_000_000 {
            if cancel && receive_turns >= 3 { break; }
            let phase = source.receiver().map(|receiver| receiver.phase());
            let turn = caller.turn(grant, |cx| if source.ready() { source.take_step(&mut output, cx) } else { source.receive_step(wire.as_bytes(), cx) }).expect("original turn");
            if phase == Some("receive") { receive_turns += 1; }
            if let Some(turn) = turn {
                assert!(turn.receiving_refusal.is_none());
                assert!(turn.value.is_ok());
                receipts.push(ControlledRetirement::retain(turn));
            }
            for _ in 0..1_000_000 {
                let Some(receipt) = receipts.last_mut() else { break };
                if receipt.terminal_is_empty() { receipts.pop(); continue; }
                if let Some(turn) = caller.turn(grant, |cx| source.close_owned_step(receipt, cx)).expect("receipt close") {
                    assert!(turn.receiving_refusal.is_none());
                    turn.value.expect("receipt retired");
                }
            }
            assert!(receipts.is_empty());
            if output.is_some() { break; }
        }
        if cancel { assert!(receive_turns >= 3); assert!(output.is_none()); }
        else { let actual = output.as_ref().expect("captured"); assert_eq!(actual, &expected); assert_eq!(actual.encode_pack(), expected.encode_pack()); }
        caller.cancel().cancel_now();
        if let Some(actual) = output.take() {
            let mut close = ControlledRetirement::retain(actual);
            for _ in 0..1_000_000 {
                if close.terminal_is_empty() { break; }
                if let Some(turn) = caller.turn(grant, |cx| source.close_owned_step(&mut close, cx)).expect("output close") { assert!(turn.receiving_refusal.is_none()); turn.value.expect("output retired"); }
            }
            assert!(close.terminal_is_empty());
        }
        for _ in 0..1_000_000 {
            if source.terminal_is_empty() { break; }
            if let OriginalJsonOutputClose::Producer(Some(turn)) = caller.turn(grant, |cx| source.close_step(cx)).expect("source close") { assert!(turn.receiving_refusal.is_none()); turn.value.expect("source retired"); }
        }
        assert!(source.terminal_is_empty());
        caller.retire(grant);
    }
    done(expected);
}
`;
next.set(test,old.get(test)!+law);
const deps=[['semio-framework-job','🧰️framework/🔨️modules/🧵️job/📦️packages/🦀️rust','features = ["testkit"], '],['semio-framework-job-native-decode','🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️decode/📦️packages/🦀️rust',''],['semio-framework-pack-json-output-receiving','🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/📦️packages/🦀️rust','']] as const;
let man=old.get(manifest)!;for(const [name,target,extra] of deps){assert.ok(!man.includes(name+" ="));const path=relative(resolve(dirname(manifest)),resolve(target)).split("\\").join("/");man+=`${name} = { ${extra}path = "${path}" }\n`;}next.set(manifest,man);
let lk=old.get(lock)!,match=lk.match(/\[\[package\]\]\nname = "semio-s-artifact-energy-model-snapshot-tests"\n[\s\S]*?\n\]/u);assert.ok(match);let entry=match[0];for(const [name] of deps){assert.ok(lk.includes(`name = "${name}"`));if(!entry.includes(` "${name}",`))entry=entry.replace("dependencies = [\n",`dependencies = [\n "${name}",\n`);}next.set(lock,lk.replace(match[0],entry));
const hash=(v:string)=>createHash("sha256").update(v).digest("hex"),rows=[],parts=[];for(const p of files){let before=old.get(p)!,after=next.get(p)!,patch=createTwoFilesPatch("a/"+p,"b/"+p,before,after,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");assert.equal(applyPatch(before,patch,{fuzzFactor:0}),after);rows.push({path:p,pre:hash(before),post:hash(after)});parts.push(patch)}
const patch=parts.join(""),out=resolve(import.meta.dir,"🗑️generated/native-json-original");mkdirSync(out,{recursive:true});writeFileSync(resolve(out,"changes.patch"),patch);writeFileSync(resolve(out,"patch-stage.json"),JSON.stringify({version:1,lane:"native-json",patch:"changes.patch",patchSha256:hash(patch),files:rows,inputs:[s+"🧬️original/🦀️.rs",s+"🧬️original/📜️carrier/🦀️.rs"].map(path=>({path,sha256:hash(readFileSync(path,"utf8"))}))},null,2)+"\n");const stage=readPatchStageV1(root,out,readLandPolicyV1());stage.verify();stage.verifyInputs(root);console.log(JSON.stringify({patch:hash(patch),files:rows.length,ready:false}));
