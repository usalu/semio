import {parsePatch,applyPatch,createTwoFilesPatch} from 'diff';import {readFile,writeFile} from 'node:fs/promises';import {join} from 'node:path';
const root='/Users/ueli/.l/3f08/c/e4eedb829d55',dir='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/';
const model='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/',base=model+'🏅️standards/🔖️1/🪆️subsets/✳️any/',owner=base+'🧬️schema/🚪️opening-census/';
const first=parsePatch(await readFile(dir+'door-opening-census-draft.patch','utf8'))[0]!;const original=applyPatch('',first,{fuzzFactor:0});if(original===false)throw Error('census draft invalid');
const imports=`use semio_s_artifact_energy_model_snapshot::original::EnergyModelSnapshot;
use semio_s_artifact_energy_model_native_mutations::{custody, retained, custody_impl};
use semio_s_artifact_energy_model_native_mutations::custody::{Bound, Cursor};
use semio_s_artifact_energy_model_native_mutations::retained::{Done, Flight, Reply};
use semio_s_artifact_energy_model_native_mutations::scalar::{Quote, invalid, scalar, nested, child, add, receipt, bind};
use semio_framework_value::{RetirementDemand, RetainedAllocationEffect, ValueError, retained_clone::{RetainedCloneRef, RetainedCloneStep}};
use std::mem::size_of;`;
const source=original.replace('use super::*;',imports);if(source===original)throw Error('import anchor missing');
const manifest=`[package]
workspace = "../../../../../../../.."
name = "semio-s-artifact-energy-model-opening-census"
version.workspace = true
edition.workspace = true
rust-version.workspace = true

[package.metadata.semio]
role = "library"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-value = { workspace = true }
semio-s-artifact-energy-model-snapshot = { workspace = true }
semio-s-artifact-energy-model-native-mutations = { workspace = true }
`;
let patch=createTwoFilesPatch('/dev/null','b/'+owner+'🦀️.rs','',source,'','',{context:3})+createTwoFilesPatch('/dev/null','b/'+owner+'📦️packages/🦀️rust/Cargo.toml','',manifest,'','',{context:3});
const wp=model+'Cargo.toml',w=await readFile(join(root,wp),'utf8');const member='🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🚪️opening-census/📦️packages/🦀️rust';
let next=w.replace('members = [\n','members = [\n    "'+member+'",\n');const anchor='[workspace.dependencies.semio-s-artifact-energy-model-native-mutations-lifecycle]';if(next===w||!next.includes(anchor))throw Error('workspace anchors changed');next=next.replace(anchor,'[workspace.dependencies.semio-s-artifact-energy-model-opening-census]\npath = "'+member+'"\n\n'+anchor);patch+=createTwoFilesPatch('a/'+wp,'b/'+wp,w,next,'','',{context:3});
const fm=base+'✏️editor/🔀️file-transfer/📦️packages/🦀️rust/Cargo.toml',before=await readFile(join(root,fm),'utf8');let assembled=before;
for(const h of parsePatch(await readFile(dir+'door-file-transfer-retarget.patch','utf8'))){if(h.newFileName?.replace(/^b\//,'')===fm){const x=applyPatch(assembled,h,{fuzzFactor:0});if(x===false)throw Error('retarget manifest mismatch');assembled=x;}}
const after=assembled.replace('[dependencies]\n','[dependencies]\nsemio-s-artifact-energy-model-opening-census = { workspace = true }\n');patch+=createTwoFilesPatch('a/'+fm,'b/'+fm,assembled,after,'','',{context:3});
await writeFile(dir+'door-opening-census-extraction.patch',patch);console.log('Prepared lower model census owner with one prospective file-transfer edge.');
