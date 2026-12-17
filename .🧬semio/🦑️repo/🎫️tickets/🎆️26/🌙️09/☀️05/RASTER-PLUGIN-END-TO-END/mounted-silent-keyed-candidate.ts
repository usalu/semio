import assert from "node:assert/strict";
import {createTwoFilesPatch} from "diff";

const path="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-foundation/🗝️keyed-dispatch-fixtures/🦀️.rs";
const original=await Bun.file(path).text();
assert.equal(new Bun.CryptoHasher("sha256").update(original).digest("hex"),"ae6f23f8e63751617e32b86952d95eca5d5ac5e9c749fb185703e436a50c9ef2");
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,`anchor drift: ${a}`);return s.replace(a,b);};
let candidate=replace(original,"pub struct KeyedTestJob {",`pub static SILENT_KEYED_STEPS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub const SILENT_KEYED_LIMIT: usize = 384;
pub const SILENT_KEYED_TARGET: &str = "__continuation_silent_fixture__";

pub struct KeyedTestJob {
        pub silent_steps: usize,`);
candidate=replace(candidate,"            let mut qualified = None;",`            if matches!(self.command.as_deref(), Some(TestCommand::CompositeEdit { child_id, .. }) if child_id.as_str() == SILENT_KEYED_TARGET) && self.silent_steps < SILENT_KEYED_LIMIT {
                self.silent_steps += 1;
                SILENT_KEYED_STEPS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                return semio_framework_job::JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            let mut qualified = None;`);
candidate=replace(candidate,"let job = KeyedTestJob { command:","let job = KeyedTestJob { silent_steps: 0, command:");
await Bun.write(new URL("./🗑️generated/mounted-silent-keyed.patch",import.meta.url),createTwoFilesPatch(path,path,original,candidate,"baseline","candidate"));
console.log(JSON.stringify({path,source:new Bun.CryptoHasher("sha256").update(original).digest("hex"),candidate:new Bun.CryptoHasher("sha256").update(candidate).digest("hex")}));
