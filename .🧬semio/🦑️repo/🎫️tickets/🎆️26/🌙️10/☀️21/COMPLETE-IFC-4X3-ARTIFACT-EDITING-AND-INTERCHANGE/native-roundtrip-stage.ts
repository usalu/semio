import {mkdir} from "node:fs/promises";
import {createHash} from "node:crypto";
import {landStageWriteV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
const root=process.cwd(),p="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/",e=p+"✏️editor/",stage=import.meta.dir+"/🗑️generated/s";
const paths=[e+"tests.rs",e+"🧪️behavior.rs",e+"🧪️support.rs",p+"📦️packages/🦀️rust/Cargo.toml"];
const expected=["142714fccf0d3b4013acff7c6673b891994a7dfae87b1e1da3a7282f36525857","b51be95b3c5080f4fdcd209810e1eb7d23d7279c1573b2baef1cf462b45ff8b3","94003b16067cc51a38308dad27a8d47f14822b38912ee3975639f78ee1f108ef","d5caf0e06133e212bf2c0e4a84f98eda03f42862eb2d60e65a8261894987e163"];
const current=await Promise.all(paths.map(x=>Bun.file(x).text()));
for(let i=0;i<paths.length;i++)if(createHash("sha256").update(current[i]!).digest("hex")!==expected[i])throw Error("stale preimage: "+paths[i]);
for(const name of ["retained-test-support.rs","blank-wall-roundtrip.rs","🧪️roundtrip.rs"])if(await Bun.file(e+name).exists())throw Error("new target already exists: "+name);
const original=current[0]!,names=["loaned","reference_operation_wire","retained_contiguous_owner_loan","retained_edit_control_case","blank_details_retained_edits_preserve_wall_identity"];
const slices=names.map(name=>{const token="fn "+name+(name==="loaned"?"<T>(":"("),at=original.indexOf(token),end=original.indexOf("\n}\n",at);if(at<0||end<0||original.indexOf(token,at+1)>=0)throw Error("function preimage");let start=at;if(name.startsWith("blank_")){const header='/// 🧱 Carries one Express ID through retained Details insertion and IFC wall retyping.\n#[test]\n';start=at-header.length;if(original.slice(start,at)!==header)throw Error("test header");}return {name,start,end:end+3,text:original.slice(start,end+3)};});
let tests=original;for(const x of [...slices].sort((a,b)=>b.start-a.start))tests=tests.slice(0,x.start)+tests.slice(x.end);
tests=tests.replace("use super::*;","use super::*;\nuse super::retained_test_support::*;");
const helpers='use super::*;\n'+slices.slice(0,4).map(x=>x.text.replace(/^fn /,"pub(crate) fn ")).join("\n");
const blank='use super::*;\nuse crate::details::Ifc4x3DetailsProvider;\nuse crate::retained_test_support::retained_edit_control_case;\nuse semio_ui_locale::Locale;\nuse semio_s_artifact_stdio_contract::editing::{SnapshotDetailPathSegment as P, SnapshotDetailsProvider};\n'+slices[4]!.text;
const behavior=current[1]!.replace('#[path = "tests.rs"]','#[path = "retained-test-support.rs"]\nmod retained_test_support;\n#[path = "blank-wall-roundtrip.rs"]\nmod blank_wall_roundtrip;\n#[path = "tests.rs"]');
const target=`//! 🧪️ Focused retained IFC wall roundtrip.
#![allow(unused_imports)]
pub use semio_s_artifact_stdio_ifc_4x3::{catalog, io, templates, validation};
mod details {
    pub use semio_s_artifact_stdio_ifc_4x3::details::*;
    pub use semio_s_artifact_stdio_ifc_details::IfcDetailsWork;
}
use semio_s_artifact_stdio_ifc_4x3::editor::*;
use semio_os_kernel as protocol;
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_plugin::{ArtifactEditor, Emit, NoConfig, NoConfigMutation, NoDraftMutation};
use semio_s_artifact_stdio_contract::editing;
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::snapshot::{IfcSnapshot, IfcValue};
use semio_s_artifact_stdio_ifc_4_mutations::standards::v4::subsets::any::schema::mutations::IfcMutation;
#[path = "retained-test-support.rs"]
mod retained_test_support;
#[path = "blank-wall-roundtrip.rs"]
mod blank_wall_roundtrip;
`;
const manifest=current[3]!+'\n[[test]]\nname = "editor-roundtrip"\npath = "../../✏️editor/🧪️roundtrip.rs"\n';
if(behavior===current[1]||tests===original||current[3]!.includes('name = "editor-roundtrip"'))throw Error("stage anchors");
await mkdir(stage,{recursive:true});
if(await Bun.file(stage+"/stage.json").exists())throw Error("stage already exists");
await Bun.write(stage+"/stage.json",JSON.stringify({version:1,id:"ifc-roundtrip",lane:"native",title:"Focus retained IFC roundtrip",bases:{},deletes:[],objects:{}}));
for(const [file,text] of [[paths[0],tests],[paths[1],behavior],[paths[3],manifest],[e+"retained-test-support.rs",helpers],[e+"blank-wall-roundtrip.rs",blank],[e+"🧪️roundtrip.rs",target]] as const)landStageWriteV1(root,stage,file!,new TextEncoder().encode(text),root);
console.log(JSON.stringify({stage,files:6,sourceHashes:expected}));
