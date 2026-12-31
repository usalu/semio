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
    source: Option<semio_plugin::NaturalFilePagedSource>,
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
        if let Some(held) = self.source.as_ref() {
            let length = held.original().ok_or_else(|| semio_framework_value::ValueError::invariant("BOM probe source is retiring"))?.len();
            return Ok(Some(if length >= 3 && self.prefix == [0xef, 0xbb, 0xbf] { 3 } else { 0 }));
        }
        let reader = self.reader.as_mut().expect("admitted reader");
        let length = reader.len()?.min(3);
        let position = reader.position();
        if position < length {
            let Some(count) = reader.advance(&mut self.prefix[position..length], cx)? else { return Ok(None) };
            if count == 0 { return Err(semio_framework_value::ValueError::invariant("BOM probe lost source bytes").into()); }
        }
        if reader.position() < length { return Ok(None); }
        if !reader.return_source(&mut self.source, cx)? { return Ok(None); }
        Ok(Some(if length == 3 && self.prefix == [0xef, 0xbb, 0xbf] { 3 } else { 0 }))
    }

    /// 🔗️ Lends the source-bound view only within the authenticated original turn.
    pub fn with_view<R>(&mut self, cx: &mut semio_plugin::StepContext<'_>, run: impl for<'view> FnOnce(PaidJsonView<'view>, &mut semio_plugin::StepContext<'_>) -> R) -> Result<Option<R>, semio_plugin::__job::OriginalTurnFailure> {
        if cx.should_yield() || cx.is_cancelled() || self.source.is_none() { return Ok(None); }
        let mut empty = None;
        let reader = self.reader.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("JSON source binding is absent"))?;
        if !reader.return_source(&mut empty, cx)? { return Ok(None); }
        let bytes = self.source.as_ref().and_then(|owner| owner.original()).ok_or_else(|| semio_framework_value::ValueError::invariant("JSON source is retiring"))?;
        let offset = if bytes.len() >= 3 && self.prefix == [0xef, 0xbb, 0xbf] { 3 } else { 0 };
        Ok(Some(run(PaidJsonView { source: bytes.retained_bytes(), offset }, cx)))
    }

    /// 📤️ Returns the same original page owner under its authenticated retirement turn.
    pub fn return_source(&mut self, output: &mut Option<semio_plugin::NaturalFilePagedSource>, cx: &mut semio_plugin::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        if self.source.is_none() {
            let Some(reader) = self.reader.as_mut() else { return Ok(true) };
            if !reader.return_source(output, cx)? { return Ok(false); }
            self.reader = None;
            return Ok(true);
        }
        if output.is_some() { return Err(semio_framework_value::ValueError::invariant("JSON source destination is occupied").into()); }
        let mut empty = None;
        let reader = self.reader.as_mut().ok_or_else(|| semio_framework_value::ValueError::invariant("JSON source binding is absent"))?;
        if !reader.return_source(&mut empty, cx)? { return Ok(false); }
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        let demand = semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<(Option<semio_plugin::NaturalFilePagedSource>, Option<semio_plugin::NaturalFilePagedSource>)>(), depth: 1, ..Default::default() };
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<bool, semio_framework_value::ValueError> {
            if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(false); }
            *output = self.source.take();
            Ok(true)
        })? else { return Ok(false) };
        cx.consume_work(work);
        if !result? { return Ok(false); }
        self.reader = None;
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        Ok(true)
    }
}

/// 🔎️ Read-only JSON view borrowing the source owner and its selected initial offset.
#[derive(Clone, Copy)]
pub struct PaidJsonView<'a> { source: &'a dyn semio_framework_pack_json::JsonReadSource, offset: usize }

impl semio_framework_pack_json::JsonReadSource for PaidJsonView<'_> {
    fn byte_len(&self) -> usize { self.source.byte_len() - self.offset }
    fn byte_at(&self, index: usize) -> Option<u8> { if index >= self.byte_len() { None } else { self.source.byte_at(self.offset + index) } }
    fn byte_work_demand(&self, index: usize) -> Result<u64, semio_framework_value::ValueError> { if index >= self.byte_len() { Ok(1) } else { self.source.byte_work_demand(self.offset + index) } }
    fn byte_span_at(&self, index: usize) -> Option<&[u8]> { if index >= self.byte_len() { None } else { self.source.byte_span_at(self.offset + index) } }
    fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, semio_framework_value::ValueError> { if index >= self.byte_len() { Ok(None) } else { self.source.byte_span_work_demand(self.offset + index) } }
}

impl Drop for PaidJsonBomPrefix {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.reader.is_none() && self.source.is_none(), "JSON probe retains its original source"); }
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
                    use semio_framework_pack_json::{JsonMemberPolicy, JsonReadLimits, JsonReadSource, JsonSourceCursor};
                    if cut == 2 && expected == 3 {
                        let mut foreign = OriginalJobFixtureCaller::admit(OperationId(732), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
                        foreign.retain_dispatch().unwrap();
                        let mut called = false;
                        assert!(foreign.turn(grant(), |cx| probe.with_view(cx, |_, _| { called = true; })).is_err());
                        assert!(!called);
                        foreign.retire(grant());
                    }
                    caller.turn(grant(), |cx| probe.with_view(cx, |view, _| {
                        assert_eq!(view.byte_len(), bytes.len() - expected);
                        for i in 0..view.byte_len() {
                            assert_eq!(view.byte_at(i), Some(bytes[expected + i]));
                            assert_eq!(view.byte_work_demand(i).unwrap(), view.source.byte_work_demand(expected + i).unwrap());
                            assert_eq!(view.byte_span_work_demand(i).unwrap(), view.source.byte_span_work_demand(expected + i).unwrap());
                        }
                        if view.byte_len() > 0 { assert_eq!(view.byte_span_at(0).unwrap().as_ptr(), first.unwrap().wrapping_add(expected)); }
                        assert_eq!(view.byte_at(usize::MAX), None);
                        let limits = JsonReadLimits { maximum_bytes: 4096, maximum_allocation_bytes: 4096, maximum_depth: 64, maximum_items: 4096 };
                        let parser = JsonSourceCursor::<_, semio_framework_value::DslValue>::new(view, JsonMemberPolicy::Reject, limits).unwrap();
                        assert_eq!(parser.position(), 0);
                    })).unwrap().expect("bound original source");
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

    #[test]
    fn original_paged_view_runs_one_paid_json_validation_step_then_cancels() {
        use semio_framework_pack_json::{JsonGrammarCursor, JsonMemberPolicy, JsonReadSource};
        use std::cell::Cell;
        struct Audited<'a> { view: PaidJsonView<'a>, reads: &'a Cell<usize> }
        impl JsonReadSource for Audited<'_> {
            fn byte_len(&self) -> usize { self.view.byte_len() }
            fn byte_at(&self, index: usize) -> Option<u8> { self.reads.set(self.reads.get() + 1); self.view.byte_at(index) }
            fn byte_work_demand(&self, index: usize) -> Result<u64, semio_framework_value::ValueError> { self.view.byte_work_demand(index) }
            fn byte_span_at(&self, index: usize) -> Option<&[u8]> { self.view.byte_span_at(index) }
            fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, semio_framework_value::ValueError> { self.view.byte_span_work_demand(index) }
        }
        let bytes = b"\xef\xbb\xbf{\"model\":{\"name\":\"uncompleted\"}}";
        let mut input: Option<semio_plugin::NaturalFilePagedSource> = Some(ControlledRetirement::new(PagedBytes::try_from_slice(bytes).unwrap()).unwrap_or_else(|_| panic!("source owner")));
        let first = input.as_ref().unwrap().original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr();
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(733), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
        caller.retain_dispatch().unwrap();
        let mut probe = PaidJsonBomPrefix::default();
        for _ in 0..128 { if caller.turn(grant(), |cx| probe.advance(&mut input, cx)).unwrap() == Some(3) { break; } }
        let mut decoder = caller.receipted_decoder(grant());
        let mut parser = JsonGrammarCursor::<semio_framework_value::DslValue>::new(JsonMemberPolicy::Reject);
        parser.bound_bulk_bytes(1);
        let reads = Cell::new(0);
        let mut did_step = false;
        for _ in 0..128 {
            caller.turn_with_decoder(grant(), &mut decoder, |cx| {
                if let Some(result) = probe.with_view(cx, |view, cx| -> Result<(), semio_plugin::__job::OriginalTurnFailure> {
                    let lookup = view.byte_work_demand(0)?;
                    let audit = Audited { view, reads: &reads };
                    let slice = RetainedCloneGrant { maximum_items: 8, maximum_copy_bytes: 1024, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
                    let work = lookup.checked_add(1).ok_or_else(|| semio_framework_value::ValueError::invariant("parser work overflow"))?;
                    let mut scope = None;
                    let opened = cx.with_native_receiving_exact(&mut scope, (slice, work), |native, offered| {
                        let action = native.with_effect(offered, work, |native, effect| -> Result<(), semio_framework_value::ValueError> {
                            let demand = semio_framework_value::RetirementDemand { depth: 64, ..Default::default() };
                            if !effect.funds(demand, work)? { return Ok(()); }
                            assert!(parser.step_source(&audit, 1, native, effect, false).map_err(|error| error.into_value_error())?.is_none());
                            assert!(effect.performed(lookup)?);
                            did_step = true;
                            Ok(())
                        })?;
                        if let Some(result) = action { result?; }
                        Ok(())
                    })?;
                    if opened {
                        let outcome = scope.expect("native source outcome");
                        assert!(!outcome.is_refused());
                        cx.consume_receiving_retained(cx.receiving_issued_grant().unwrap(), parser.normal_step_progress())?;
                    }
                    Ok(())
                })? { result?; }
                Ok(())
            }).unwrap();
            if did_step { break; }
        }
        assert!(did_step);
        assert_eq!(reads.get(), 1);
        assert_eq!(parser.validated_position(), 1);
        assert_eq!(parser.position(), 0);
        caller.cancel().cancel_now();
        assert!(caller.turn(grant(), |cx| probe.with_view(cx, |_, _| panic!("cancelled view"))).unwrap().is_none());
        assert_eq!(parser.validated_position(), 1);
        let mut grammar = ControlledRetirement::retain(parser);
        for _ in 0..10000 {
            if grammar.terminal_is_empty() { break; }
            caller.turn(grant(), |cx| cx.with_original_retirement(|cx| { let body = cx.retained_grant().maximum_copy_bytes; let demand = grammar.next_demand(body)?; close_original_effect_step(cx, demand, |effect| grammar.step(body, effect))?; Ok(()) })).unwrap();
        }
        assert!(grammar.terminal_is_empty());
        let mut returned = None;
        for _ in 0..128 { if returned.is_some() { break; } caller.turn(grant(), |cx| cx.with_original_retirement(|cx| probe.return_source(&mut returned, cx))).unwrap(); }
        let mut owner = returned.expect("same source returned");
        assert_eq!(owner.original().unwrap().retained_bytes().contiguous_at(0).unwrap().as_ptr(), first);
        for _ in 0..10000 { if owner.terminal_is_empty() { break; } caller.turn(grant(), |cx| cx.with_original_retirement(|cx| { let body = cx.retained_grant().maximum_copy_bytes; let demand = owner.next_demand(body)?; close_original_effect_step(cx, demand, |effect| owner.step(body, effect))?; Ok(()) })).unwrap(); }
        assert!(owner.terminal_is_empty());
        caller.close_decoder(&mut decoder, grant());
        drop(owner); drop(grammar); drop(probe); caller.retire(grant());
    }
}
`;
const rust=code.replace(/\\u\{([0-9a-f]+)\}/giu,(_,hex)=>String.fromCodePoint(parseInt(hex,16))).replace(/\\uFE0F/gu,String.fromCodePoint(0xfe0f));next.set(source,old.get(source)!+rust);let man=old.get(manifest)!,needle='semio-framework-job = { workspace = true }';assert.equal(man.split(needle).length,2);man=man.replace(needle,'semio-framework-job = { workspace = true, features = ["testkit"] }');assert.equal(man.split('semio-framework-pack-json = { workspace = true }').length,2);man=man.replace('semio-framework-pack-json = { workspace = true }\n','');man=man.replace('[dependencies]\n','[dependencies]\nsemio-framework-pack-json = { workspace = true }\n');next.set(manifest,man);
const hash=(v:string)=>createHash("sha256").update(v).digest("hex"),rows=[],parts=[];for(const p of files){let before=old.get(p)!,after=next.get(p)!,patch=createTwoFilesPatch("a/"+p,"b/"+p,before,after,"","").replace(/^={3,}\n/u,"diff --git a/"+p+" b/"+p+"\n").replace(/^(--- a\/[^\n]*?)\t\n/gmu,"$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu,"$1\n");assert.equal(applyPatch(before,patch,{fuzzFactor:0}),after);rows.push({path:p,pre:hash(before),post:hash(after)});parts.push(patch)}
const patch=parts.join(""),out=resolve(import.meta.dir,"🗑️generated/paid-json-one-step");mkdirSync(out,{recursive:true});writeFileSync(resolve(out,"changes.patch"),patch);writeFileSync(resolve(out,"patch-stage.json"),JSON.stringify({version:1,lane:"json-one-step",patch:"changes.patch",patchSha256:hash(patch),files:rows,inputs:[{path:lock,sha256:hash(readFileSync(lock,"utf8"))}]},null,2)+"\n");const stage=readPatchStageV1(root,out,readLandPolicyV1());stage.verify();stage.verifyInputs(root);console.log(JSON.stringify({patch:hash(patch),files:rows.length,ready:false}));
