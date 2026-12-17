import assert from "node:assert/strict";
import {createTwoFilesPatch} from "diff";

export const path="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/👷️jobs/📥️staging/⏳️operation-progress/🦀️.rs";
export async function buildCancellation(){
const original=await Bun.file(path).text();
const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
assert.equal(hash(original),"44981f9449f8e70cd625475b16984588ac40fa03f062fd1bf77c21e8ffe3bba2");
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"anchor drift");return s.replace(a,b);};
const tests=await Bun.file(new URL("./cancel-publication-race-tests.rs",import.meta.url)).text();
const fixturePath=path.replace("🦀️.rs","🧪️tests/v.json");
assert(!(await Bun.file(fixturePath).exists()),"fixture already exists");
const fixture=await Bun.file(new URL("./cancel-publication-race.fixture.json",import.meta.url)).text();
const red=original+"\n"+tests;
let green=replace(red,'if (operation.published_artifact || operation.published_config || operation.published_window_config) && !operation.user_cancel_requested { return Err(operation_already_finished_fault()); }',`if (operation.published_artifact || operation.published_config || operation.published_window_config) && !operation.user_cancel_requested {
            let mut result=ToolOperations::<A>::empty_result(CANCEL_TYPED_OPERATION_ACTION_ID, meta, Vec::new(), Vec::new(), A::operation_progress_scope()).await;
            result.output=cancellation_publication_won_output();
            return Ok(result);
        }`);
green=replace(green,`/// 🏁️ The operation a Cancel names has already finished: a real refusal with a localized notice instead of a silent no-op.
fn operation_already_finished_fault() -> Fault {
    Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.cancellation-already-finished"), "the operation to cancel has already finished")
}`,`/// 🏁️ A published lane won the race; false is the reserved cancellation action's non-admission disposition.
fn cancellation_publication_won_output() -> DslValue {
    DslValue::Bool(false)
}`);
green=replace(green,'use semio_framework::{Fault, FaultCode, FaultOrigin};','use semio_framework::Fault;');
return {path,original,red,green,fixturePath,fixture};
}
if(import.meta.main){
const {original,red,green,fixturePath,fixture}=await buildCancellation();
const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
const out=new URL("./🗑️generated/",import.meta.url);
const fixturePatch=createTwoFilesPatch("/dev/null",fixturePath,"",fixture,"","candidate");
await Bun.write(new URL("cancel-publication-race-red.patch",out),createTwoFilesPatch(path,path,original,red,"baseline","red")+fixturePatch);
await Bun.write(new URL("cancel-publication-race-green.patch",out),createTwoFilesPatch(path,path,original,green,"baseline","candidate")+fixturePatch);
console.log(JSON.stringify({path,original:hash(original),red:hash(red),candidate:hash(green)}));
}
