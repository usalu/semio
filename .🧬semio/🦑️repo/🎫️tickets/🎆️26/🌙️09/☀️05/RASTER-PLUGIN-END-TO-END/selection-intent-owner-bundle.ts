import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {createTwoFilesPatch} from "diff";
import {buildRevalidation} from "./interaction-revalidation-bundle.ts";
const plugin="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin",components=plugin+"/🧵️instance/🏪️stores/📥️staging/🧱️components/🦀️.rs",interaction=plugin+"/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs",close=plugin+"/🧵️instance/🏁️close-maintenance/🔒️close-ladder/🦀️.rs",test=plugin+"/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🦀️.rs",fixture=plugin+"/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/intent.json";
const expected=new Map([[components,"c30c0459a4fcde5df241daf2f4d102e99c01e310ffdf60327a84d3d8c417db39"],[interaction,"ee27c6b41a45ca632d37695d0be28361ada0ad361401f99b5b45eaad5cde73e1"],[close,"f6d737f9fb522a10d3126094fd332a0943e5501e8462958589fe5cf663fda32a"],[test,"146dc9f2be5d0a011d009ec6317f164421f93ac8e65576a9bf766977b37b4316"]]);
const hash=(text:string)=>new Bun.CryptoHasher("sha256").update(text).digest("hex");
const once=(text:string,a:string,b:string)=>{assert.equal(text.split(a).length,2,"anchor: "+a);return text.replace(a,b)};
export async function buildIntent(useRevalidation=false){
 const base=new Map<string,string>();for(const [path,digest] of expected){const text=await readFile(path,"utf8");assert.equal(hash(text),digest,"source changed: "+path);base.set(path,text);}
 assert(!(await Bun.file(fixture).exists()),"fixture path exists");
 const module=await readFile(join(import.meta.dir,"selection-intent-authority.rs"),"utf8"),testBody=await readFile(join(import.meta.dir,"selection-intent-owner-test.rs"),"utf8"),testFixture=await readFile(join(import.meta.dir,"selection-intent-owner.fixture.json"),"utf8");
 let c=once(base.get(components)!,"/// 🎷️ Local interaction:",module+"\n/// 🎷️ Local interaction:");
 c=once(c,"    pub local_interaction_authority: semio_plugin_interaction::authority::LocalInteractionTopologyAuthority,","    pub local_interaction_authority: semio_plugin_interaction::authority::LocalInteractionTopologyAuthority,\n    pub selection_intents: SelectionIntentAuthority,");
 c=once(c,"            local_interaction_authority: Default::default(),","            local_interaction_authority: Default::default(),\n            selection_intents: SelectionIntentAuthority::new(),");
 let i=useRevalidation?(await buildRevalidation()).candidate:base.get(interaction)!;
 i=once(i,'        let verb = InteractionVerb::of_action(action).ok_or_else(|| plugin_sdk_fault(format!("{action} is not one of the six framework interaction verbs")))?;', '        let verb = InteractionVerb::of_action(action).ok_or_else(|| plugin_sdk_fault(format!("{action} is not one of the six framework interaction verbs")))?;\n        if verb != InteractionVerb::Hover { self.interaction.selection_intents.selection_intent(); }');
 i=once(i,"    async fn persist_interaction_writes(&mut self, writes: &[InteractionWrite], mut state: protocol::InteractionState, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<(), Fault> {", "    async fn persist_interaction_writes(&mut self, writes: &[InteractionWrite], mut state: protocol::InteractionState, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<(), Fault> {\n        if !writes.is_empty() { self.interaction.selection_intents.selection_intent(); }");
 let r=once(base.get(close)!,"self.interaction.local_interaction_authority.close();","self.interaction.selection_intents.retire();self.interaction.local_interaction_authority.close();");
 let tests=base.get(test)!+"\n"+testBody;const common=new Map([[test,tests],[fixture,testFixture]]),green=new Map([[components,c],[interaction,i],[close,r],...common]);
 return {base,common,green,expected};
}
if(import.meta.main){const out=await buildIntent(process.argv.includes("--revalidation"));for(const [path,content] of out.green){console.log(hash(content),path);if(process.argv.includes("--patch"))console.log(createTwoFilesPatch("a/"+path,"b/"+path,out.base.get(path)??"",content));}console.log("in-memory only; no source writes");}
