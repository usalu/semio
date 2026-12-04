import assert from "node:assert/strict";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
const {pinnedRustToolchainV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🟦️.ts"));

const file="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs";
const source=await Bun.file(file).text();
const macro=source.slice(source.indexOf("#[macro_export]\nmacro_rules! bounded_first_step_tool_proofs"));
assert.ok(macro.startsWith("#[macro_export]") && macro.trimEnd().endsWith("}"));

const expected=await Bun.file(new URL("./fem-proof-controller-cases.json",import.meta.url)).json();
const clauses=["contract: (), tools: [", "tools: {", "contract: (), tools: ["];
const cases=expected.map(({form,controller,tool,schema},index)=>{
    const selector=form==="literal"?JSON.stringify(controller):"crate::CONTROLLER_ID";
    const tools=clauses[index]+JSON.stringify(tool)+(index===1?" => () }":"]");
    return `
mod case_${index}{
    pub fn check(){for proof in bounded_first_step_tool_proofs(){println!("{}|{}|{}|{}","${form}",proof.0,proof.1,proof.2);}}
    bounded_first_step_tool_proofs! { owner: (), owner_file: "fixture.rs", controller: ${selector}, artifact_schema: ${JSON.stringify(schema)}, factory: "exact", ${tools} }
}
`;
}).join("");
const stub=`
const CONTROLLER_ID: &str = "named-fem-controller";
pub mod tool_contract {
    pub struct ArtifactBoundedFirstStepProof(pub &'static str,pub &'static str,pub &'static str);
    impl ArtifactBoundedFirstStepProof {
        pub fn new<A>(_: &'static str, controller: &'static str, _: &'static str, tool: &'static str, schema: &'static str, _: ()) -> Self {Self(controller,tool,schema)}
    }
}
`;
const scratch=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const input=resolve(scratch,"fem-proof-controller-law.rs");
const exe=resolve(scratch,process.platform==="win32"?"fem-proof-controller-law.exe":"fem-proof-controller-law");
await Bun.write(input,macro+stub+cases+"fn main(){case_0::check();case_1::check();case_2::check();}\n");
const pin=pinnedRustToolchainV1();
const comp=Bun.spawnSync([process.argv[2],"--edition=2024","--crate-name","fem_proof_controller_law",input,"-o",exe],{env:{...process.env,...pin.environment}});
assert.equal(comp.exitCode,0,comp.stderr.toString());
const checked=Bun.spawnSync([exe]);
assert.equal(checked.exitCode,0,checked.stderr.toString());
const actual=checked.stdout.toString().trim().split(/\r?\n/).map(line=>{const [form,controller,tool,schema]=line.split("|");return {form,controller,tool,schema};});
assert.deepEqual(actual,expected);
console.log(JSON.stringify(actual));
