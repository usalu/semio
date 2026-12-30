import {readFileSync,writeFileSync} from "node:fs";
import {createTwoFilesPatch} from "diff";
import assert from "node:assert/strict";
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const paths={old:base+"🖥️editor-impl/🌧️portable-capture/🦀️.rs",oldStage:base+"🖥️editor-impl/🌧️portable-capture/📝️stage.rs",fresh:base+"🔀️file-transfer/🌧️portable-capture/🦀️.rs",stage:base+"🔀️file-transfer/🌧️portable-capture/📝️stage.rs",transfer:base+"🔀️file-transfer/🦀️.rs",editor:base+"🖥️editor-impl/🦀️.rs",cargo:base+"🔀️file-transfer/📦️packages/🦀️rust/Cargo.toml"};
let patch="";
function alter(path:string,fn:(v:string)=>string){const a=readFileSync(path,"utf8"),b=fn(a);assert.notEqual(a,b,path);patch+=createTwoFilesPatch("a/"+path,"b/"+path,a,b,"","")}
function one(s:string,a:string,b:string){assert.equal(s.split(a).length,2,a);return s.replace(a,b)}
const original=readFileSync(paths.old,"utf8");let moved=original.replaceAll("pub(super) const ACTION", "pub const ACTION").replaceAll("pub(super) const SPEC", "pub const SPEC").replaceAll("pub(super) fn admit", "pub fn admit");assert.notEqual(original,moved);
const raw=createTwoFilesPatch("a/"+paths.old,"b/"+paths.fresh,original,moved,"","");const hunk=raw.slice(raw.indexOf("@@"));
patch+=`diff --git a/${paths.old} b/${paths.fresh}\nsimilarity index 99%\nrename from ${paths.old}\nrename to ${paths.fresh}\n--- a/${paths.old}\n+++ b/${paths.fresh}\n${hunk}`;
patch+=`diff --git a/${paths.oldStage} b/${paths.stage}\nsimilarity index 100%\nrename from ${paths.oldStage}\nrename to ${paths.stage}\n`;
for(const name of ["🧪️stage.rs","🧪️stage.json","🧪️stage.test.ts"]){const from=base+"🖥️editor-impl/🌧️portable-capture/"+name,to=base+"🔀️file-transfer/🌧️portable-capture/"+name;patch+=`diff --git a/${from} b/${to}\nsimilarity index 100%\nrename from ${from}\nrename to ${to}\n`;}
alter(paths.transfer,s=>one(s,"use snapshot::EnergyModelSnapshot;",`use snapshot::EnergyModelSnapshot;\nuse semio_os_kernel as store;\nuse semio_s_artifact_energy_model_mutations as mutations;\n\n#[path = "🌧️portable-capture/🦀️.rs"]\npub mod portable_capture;`));
alter(paths.editor,s=>one(s,`#[path = "🌧️portable-capture/🦀️.rs"]\nmod portable_capture;`,`use crate::file_transfer::portable_capture;`));
alter(paths.cargo,s=>one(s,"[dependencies]\n",`[dependencies]\nsemio-framework-job = { workspace = true }\nsemio-os-kernel = { workspace = true }\nsemio-s-artifact-energy-model-mutations = { workspace = true }\n`));
writeFileSync(import.meta.dir+"/e4-portable-owner-draft.patch",patch);console.log(`prepared ${Buffer.byteLength(patch)} byte rename-based patch`);
