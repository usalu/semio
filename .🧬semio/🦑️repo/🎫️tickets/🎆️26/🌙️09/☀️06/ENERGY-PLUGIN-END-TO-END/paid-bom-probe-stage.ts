import {strict as assert} from "node:assert";
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {createTwoFilesPatch,applyPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),a="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",source=a+"📄️natural-file/🦀️.rs",manifest=a+"🔀️file-transfer/📦️packages/🦀️rust/Cargo.toml",lock="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock",files=[source,manifest],old=new Map(files.map(p=>[p,readFileSync(p,"utf8")])),next=new Map(old);
const code=String.raw`
/// 🧭️ Reads only the initial BOM from one paid original paged source without deciding its format.
#[derive(Default)]
pub struct PaidJsonBomPrefix {
    reader: Option<semio_plugin::NaturalFilePagedRead>,
    prefix: [u8; 3],
}

impl PaidJsonBomPrefix {
    /// 📍️ Advances the original reader until it can report the JSON parser's initial offset.
    pub fn advance(&mut self, source: &mut Option<semio_plugin::NaturalFilePagedSource>, cx: &mut semio_plugin::StepContext<'_>) -> Result<Option<usize>, semio_plugin::__job::OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() { return Ok(None); }
        if self.reader.is_none() {
            semio_plugin::NaturalFilePagedRead::admit(source, &mut self.reader, cx)?;
            return Ok(None);
        }
        if source.is_some() { return Err(semio_framework_value::ValueError::invariant("BOM probe source is duplicated").into()); }
        let reader = self.reader.as_mut().expect("admitted reader");
        let length = reader.len()?.min(3);
        let position = reader.position();
        if position < length {
            let Some(count) = reader.advance(&mut self.prefix[position..length], cx)? else { return Ok(None) };
            if count == 0 { return Err(semio_framework_value::ValueError::invariant("BOM probe lost source bytes").into()); }
        }
        if reader.position() < length { return Ok(None); }
        Ok(Some(if length == 3 && self.prefix == [0xef, 0xbb, 0xbf] { 3 } else { 0 }))
    }

    /// 📤️ Returns the same original page owner under its authenticated retirement turn.
    pub fn return_source(&mut self, output: &mut Option<semio_plugin::NaturalFilePagedSource>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let Some(reader) = self.reader.as_mut() else { return Ok(true) };
        if !reader.return_source(output, cx)? { return Ok(false); }
        self.reader = None;
        Ok(true)
    }
}

impl Drop for PaidJsonBomPrefix {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.reader.is_none(), "BOM probe retains its original source"); }
}

#[cfg(test)]
mod paid_json_bom_tests {
    use super::*;
    use semio_framework_job::{close_original_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{paged::PagedBytes, retained_clone::RetainedCloneGrant, retirement::controlled::ControlledRetirement};
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }
    #[test]
    fn paid_bom_prefix_preserves_original_source_on_denial_and_cancellation() {
        for (bytes, expected) in [(b"".as_slice(), 0), (b"{".as_slice(), 0), (b"\xef\xbb".as_slice(), 0), (b"\xef\xbb\xbf{}".as_slice(), 3), (b" \xef\xbb\xbf{}".as_slice(), 0), (b"\xef\xbb\xbf\xef\xbb\xbf{}".as_slice(), 3)] {
            for cut in 0..3 {
                let mut input: Option<semio_plugin::NaturalFilePagedSource> = Some(ControlledRetirement::new(PagedBytes::try_from_slice(bytes).unwrap()).unwrap_or_else(|_| panic!("source owner")));
                let first = input.as_ref().unwrap().original().unwrap().retained_bytes().contiguous_at(0).map(|p| p.as_ptr());
                let mut caller = OriginalJobFixtureCaller::admit(OperationId(731), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
                caller.retain_dispatch().unwrap();
                let mut probe = PaidJsonBomPrefix::default();
                assert_eq!(caller.turn(grant(), |cx| probe.advance(&mut input, cx)).unwrap(), None);
                if !bytes.is_empty() {
                    let before = probe.prefix;
                    assert_eq!(caller.turn(grant(), |cx| cx.with_original_work_loan(1, u64::MAX, |cx| probe.advance(&mut input, cx))).unwrap(), None);
                    assert_eq!(probe.prefix, before);
                }
                if cut == 0 { caller.cancel().cancel_now(); assert_eq!(caller.turn(grant(), |cx| probe.advance(&mut input, cx)).unwrap(), None); }
                else {
                    let mut offset = None;
                    for _ in 0..128 { if offset.is_some() { break; } offset = caller.turn(grant(), |cx| probe.advance(&mut input, cx)).unwrap(); }
                    assert_eq!(offset, Some(expected));
                    if cut == 1 { caller.cancel().cancel_now(); assert_eq!(caller.turn(grant(), |cx| probe.advance(&mut input, cx)).unwrap(), None); }
                }
                let mut returned = None;
                for _ in 0..128 { if returned.is_some() { break; } caller.turn(grant(), |cx| cx.with_original_retirement(|cx| probe.return_source(&mut returned, cx))).unwrap(); }
                let mut owner = returned.expect("same source returned");
                assert_eq!(owner.original().unwrap().retained_bytes().contiguous_at(0).map(|p| p.as_ptr()), first);
                if !bytes.is_empty() { assert_eq!(owner.original().unwrap().retained_bytes().contiguous_at(0).unwrap(), bytes); }
                for _ in 0..10000 { if owner.terminal_is_empty() { break; } caller.turn(grant(), |cx| cx.with_original_retirement(|cx| { let body = cx.retained_grant().maximum_copy_bytes; let demand = owner.next_demand(body)?; close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?; Ok(()) })).unwrap(); }
                assert!(owner.terminal_is_empty());
                drop(owner); drop(probe); caller.retire(grant());
            }
        }
    }
}
`;
const rust=code.replace(/\\u\{([0-9a-f]+)\}/giu,(_,hex)=>String.fromCodePoint(parseInt(hex,16))).replace(/\\uFE0F/gu,String.fromCodePoint(0xfe0f));next.set(source,old.get(source)!+rust);let man=old.get(manifest)!,needle='semio-framework-job = { workspace = true }';assert.equal(man.split(needle).length,2);next.set(manifest,man.replace(needle,'semio-framework-job = { workspace = true, features = ["testkit"] }'));
const hash=(v:string)=>createHash("sha256").update(v).digest("hex"),rows=[],parts=[];for(const p of files){let before=old.get(p)!,after=next.get(p)!,patch=createTwoFilesPatch("a/"+p,"b/"+p,before,after,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");assert.equal(applyPatch(before,patch,{fuzzFactor:0}),after);rows.push({path:p,pre:hash(before),post:hash(after)});parts.push(patch)}
const patch=parts.join(""),out=resolve(import.meta.dir,"🗑️generated/paid-bom-probe");mkdirSync(out,{recursive:true});writeFileSync(resolve(out,"changes.patch"),patch);writeFileSync(resolve(out,"patch-stage.json"),JSON.stringify({version:1,lane:"paid-bom",patch:"changes.patch",patchSha256:hash(patch),files:rows,inputs:[{path:lock,sha256:hash(readFileSync(lock,"utf8"))}]},null,2)+"\n");const stage=readPatchStageV1(root,out,readLandPolicyV1());stage.verify();stage.verifyInputs(root);console.log(JSON.stringify({patch:hash(patch),files:rows.length,ready:false}));
