import {strict as assert} from "node:assert";
import {applyPatch, parsePatch} from "diff";
import Parser from "web-tree-sitter";
import {fileURLToPath} from "node:url";
import {resolve} from "node:path";
const model="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/";
const root=model+"🏅️standards/🔖️1/🪆️subsets/✳️any/";
const mu=root+"🧬️schema/🧬️mutations/";
const aggregate=mu+"🦀️.rs", derive=mu+"✨️derive/🎯️action/🦀️.rs", editor=root+"✏️editor/🎮️commands/🦀️.rs";
const patch=parsePatch(await Bun.file(new URL("./mutation-action-editor.patch",import.meta.url)).text());
async function overlay(path:string) { const before=await Bun.file(path).text(); const entry=patch.find(x=>x.newFileName==="b/"+path); if(!entry)return before; const after=applyPatch(before,entry,{fuzzFactor:0}); if(after===false)throw Error("patch drift: "+path); return after; }
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
function variants(s:string) { const tree=parser.parse(s); assert.equal(tree.rootNode.hasError(),false); const en=tree.rootNode.namedChildren.find(n=>n.type==="enum_item"&&n.childForFieldName("name")?.text==="EnergyModelMutation"); assert.ok(en); const list=en.namedChildren.find(n=>n.type==="enum_variant_list"); assert.ok(list); return list.namedChildren.filter(n=>n.type==="enum_variant").map(n=>({name:n.childForFieldName("name")!.text,type:n.namedChildren.find(c=>c.type==="ordered_field_declaration_list")!.text.slice(1,-1)})); }
const source=await Bun.file(aggregate).text(),before=variants(source), after=variants(await overlay(aggregate));
assert.deepEqual(after,before); assert.equal(before.length,313); assert.equal(new Set(before.map(x=>x.name)).size,before.length);
const prior=await Bun.file(derive).text(), proposed=await overlay(derive), command=await overlay(editor);
for(const anchor of ["for variant in &data.variants", "variant.ident.to_string()", "NativeActionFactory::<Self>::of::<#ty>()"]) assert.ok(prior.includes(anchor),anchor);
for(const anchor of ["data.variants.iter().enumerate()", "variant.ident.to_string()", "pub use #ty as #alias", "#(#entries),*"]) assert.ok(proposed.includes(anchor),anchor);
assert.ok(command.includes("if *action!=descriptor.aggregate_variant{return None}"));
assert.ok(command.includes("ENERGY_MODEL_ORIGINAL_ACTION_RECEIVERS.get(index)"));
const schema=await Bun.file(mu+"🔣️.json").json(); const refs=schema.oneOf.map((x:{$ref:string})=>x.$ref.split("/").at(-2)); assert.equal(refs.length,313);assert.equal(new Set(refs).size,313);
const slugs=before.map(x=>x.name.replace(/([a-z0-9])([A-Z])/g,"$1-$2").replace(/([A-Z])([A-Z][a-z])/g,"$1-$2").toLowerCase());
assert.deepEqual([...slugs].sort(),[...refs].sort());
const schemaOrderDifferences=slugs.filter((slug,index)=>slug!==refs[index]).length;
assert.ok(command.includes("energy_model_native_action_roster!(define_native_action_receivers)"));
assert.ok(command.includes("NativeActionFactory::<semio_s_artifact_energy_model_mutations::EnergyModelMutation>::of::<$leaf>()"));
const manifest=await Bun.file(root+"✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml").text();
for(const dep of ["semio-s-artifact-energy-model-mutations", "semio-s-artifact-energy-model-native-mutations-single"])assert.ok(manifest.includes(dep+" = { workspace = true }"));
const lower=mu+"🧳️native-singletons/🎯️action/🧪️tests/🦀️.rs",lowerBefore=await Bun.file(lower).text(),lowerAfter=await overlay(lower);
const expectedLower=lowerBefore.replace("#[derive(semio_framework_value::RetireOwned,semio_s_artifact_energy_model_native_derive::EnergyNativeActions)]enum Operations{Rename(Rename)}","#[derive(semio_framework_value::RetireOwned)]enum Operations{Rename(Rename)}").replace('assert!(Operations::original_action_receiver(law["unknown"].as_str().unwrap()).is_none());let factory=Operations::original_action_receiver("Rename").unwrap();',"let factory=NativeActionFactory::<Operations>::of::<Rename>();");
assert.deepEqual(lowerAfter,expectedLower);assert.ok(command.includes("descriptor(ENERGY_MODEL_NATIVE_DESCRIPTORS.len()).is_none()"));assert.ok(command.includes("args_bridge::command_from_action(unknown,None).is_err()"));
const aliases=new Map([...source.matchAll(/extern crate (\w+) as (\w+);/g)].map(m=>[m[2],m[1].replaceAll("_","-")]));
const workspace:any=Bun.TOML.parse(await Bun.file(model+"Cargo.toml").text());const roots=new Map<string,string>();let publicRefs=0;
for(const {type} of before) {
 const parts=type.split("::");assert.equal(parts.shift(),"crate");const alias=parts.shift()!,packageName=aliases.get(alias);assert.ok(packageName,alias);
 const dependency=workspace.workspace.dependencies[packageName];assert.ok(dependency?.path,packageName);const dir=resolve(model,dependency.path);
 let rootSource=roots.get(dir);if(rootSource===undefined){const manifest:any=Bun.TOML.parse(await Bun.file(dir+"/Cargo.toml").text());rootSource=await Bun.file(resolve(dir,manifest.lib.path)).text();roots.set(dir,rootSource)}
 const leaf=parts.at(-1)!;
 if(parts.length===1){assert.ok(new RegExp(`pub use [^;]*\\b${leaf}\\b`).test(rootSource),type)}
 else {assert.equal(parts.length,2,type);const module=parts[0]!;const match=rootSource.match(new RegExp(`#\\[path\\s*=\\s*"([^"]+)"\\]\\s*pub mod ${module}\\s*;`));assert.ok(match,type);const leafSource=await Bun.file(resolve(dir,"../..",match[1]!)).text();assert.ok(new RegExp(`pub (?:struct|enum|type) ${leaf}\\b`).test(leafSource),type)}
 publicRefs++;
}
console.log(`Tree-sitter: ${before.length} ordered variants unchanged; JSON schema: ${refs.length} equal-set references (${schemaOrderDifferences} position differences); ${publicRefs} source-level public leaf routes across ${roots.size} owners; existing dependencies only. Rust privacy, macro hygiene, full graph and code generation remain uncompiled.`);
