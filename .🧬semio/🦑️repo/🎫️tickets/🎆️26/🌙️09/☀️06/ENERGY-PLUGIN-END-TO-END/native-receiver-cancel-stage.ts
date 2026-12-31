import {strict as assert} from "node:assert";
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch,applyPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model",s=base+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/",bridge=s+"🧬️original/🌉️bridge/🦀️.rs",test=s+"🧪️tests/🔬️bestest-load/🦀️.rs",manifest=s+"🧪️tests/📦️packages/🦀️rust/Cargo.toml",lock=base+"/Cargo.lock";
const files=[bridge,test],original=new Map(files.map(p=>[p,readFileSync(p,"utf8")])),next=new Map(original),once=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"preimage drift");return s.replace(a,b)};
let source=next.get(bridge)!;
source=once(source,"pub fn receive_stepped<T:NativeReceive<DslValue>+RetireOwned>(value:DslValue)->Result<T,ValueError>{\n let mut wallet=bridge_wallet();","pub fn receive_stepped<T:NativeReceive<DslValue>+RetireOwned>(value:DslValue)->Result<T,ValueError>{receive_stepped_observed(value,|_|true)}\n\n#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum NativeSnapshotReceivePhase { Source, Receive }\n\n/// 🛑️ Checks cancellation while receiving and drives paid retirement before returning.\npub fn receive_stepped_observed<T:NativeReceive<DslValue>+RetireOwned>(value:DslValue,mut proceed:impl FnMut(NativeSnapshotReceivePhase)->bool)->Result<T,ValueError>{\n let mut wallet=bridge_wallet();");
source=once(source," let mut callback=|_|true;\n let mut native=NativeDecodeControl::new(bridge_stock().maximum_capacity_bytes,&mut callback);"," let draining=std::cell::Cell::new(false);\n let phase=std::cell::Cell::new(NativeSnapshotReceivePhase::Source);\n let mut callback=|_|draining.get()||proceed(phase.get());\n let mut native=NativeDecodeControl::new(bridge_stock().maximum_capacity_bytes,&mut callback);");
source=once(source,"  let mut work=OriginalWorkAuthority::new(StepWork{quantum:u64::try_from(wallet.remaining_work()).unwrap_or(u64::MAX),turn:turn.identity()});","  phase.set(NativeSnapshotReceivePhase::Receive);\n  let mut work=OriginalWorkAuthority::new(StepWork{quantum:u64::try_from(wallet.remaining_work()).unwrap_or(u64::MAX),turn:turn.identity()});");
source=once(source," })();\n let mut closed:Result<(),ValueError>=Ok(());"," })();\n draining.set(true);\n let mut closed:Result<(),ValueError>=Ok(());");next.set(bridge,source);
const law=String.raw`
#[test]
fn native_receiver_cancellation_closes_and_preserves_exact_success() {
    use semio_framework_value::ValueRefusalKind;
    use semio_s_artifact_energy_model_snapshot_bridge::{receive_stepped_observed,NativeSnapshotReceivePhase};
    let document = EnergyModelSnapshot::document_value(&semio_s_plugin_energy_engine_bestest::model("600").expect("case"));
    let expected = EnergyModelSnapshot::from_document(document.clone()).expect("direct");
    let received = receive_stepped_observed::<EnergyModelSnapshot>(document.clone(), |_| true).expect("received");
    assert_eq!(received, expected);
    assert_eq!(received.encode_pack(), expected.encode_pack());
    done(received);
    done(expected);
    for limit in [1, 8, 64] {
        let mut calls = 0;
        let result = receive_stepped_observed::<EnergyModelSnapshot>(document.clone(), |phase| { if phase == NativeSnapshotReceivePhase::Source { return true; } calls += 1; calls < limit });
        let error = match result { Err(error) => error, Ok(snapshot) => { done(snapshot); panic!("cancellation was not observed") } };
        assert_eq!(calls, limit);
        assert_eq!(error.kind, ValueRefusalKind::Canceled);
    }
}
`;
next.set(test,next.get(test)!+law);
const hash=(v:string)=>createHash("sha256").update(v).digest("hex"),rows=[],parts=[];
for(const p of files){let before=original.get(p)!,after=next.get(p)!,patch=createTwoFilesPatch("a/"+p,"b/"+p,before,after,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");assert.equal(applyPatch(before,patch,{fuzzFactor:0}),after);rows.push({path:p,pre:hash(before),post:hash(after)});parts.push(patch)}
const man=readFileSync(manifest,"utf8"),lk=readFileSync(lock,"utf8");assert.ok(man.includes("semio-s-artifact-energy-model-snapshot-bridge = { workspace = true }"));assert.ok(lk.match(/\[\[package\]\]\nname = "semio-s-artifact-energy-model-snapshot-tests"\n[\s\S]*?\n\]/u)?.[0].includes(' "semio-s-artifact-energy-model-snapshot-bridge",'));
const patch=parts.join(""),out=resolve(import.meta.dir,"🗑️generated/native-receiver-cancel");mkdirSync(out,{recursive:true});writeFileSync(resolve(out,"changes.patch"),patch);writeFileSync(resolve(out,"patch-stage.json"),JSON.stringify({version:1,lane:"native-receiver",patch:"changes.patch",patchSha256:hash(patch),files:rows,inputs:[manifest,lock,s+"🧬️original/🦀️.rs",s+"🧬️original/📜️carrier/🦀️.rs"].map(path=>({path,sha256:hash(readFileSync(path,"utf8"))}))},null,2)+"\n");const stage=readPatchStageV1(root,out,readLandPolicyV1());stage.verify();stage.verifyInputs(root);console.log(JSON.stringify({patch:hash(patch),files:rows.length,inputs:4,ready:false}));
