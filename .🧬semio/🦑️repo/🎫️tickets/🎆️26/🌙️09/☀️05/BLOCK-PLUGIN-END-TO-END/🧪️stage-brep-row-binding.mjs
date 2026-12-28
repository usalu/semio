import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root="✏️s/🔌️plugins/🧱️block/🧬️schema/🧱️document-fields",file=`${root}/🦀️.rs`,retire=`${root}/♻️retirement/🦀️.rs`;
const before=readFileSync(file,"utf8"),oldRetire=readFileSync(retire,"utf8"),anchor="/// 🧱️ One representation (mesh at a LOD/tag combination) a kind ships with — semio_compose_rs's \"Representation\".",field="    pub mesh_url: Option<String>,\n    #[value(default)]\n";
const retirement="semio_framework_value::artifact_retire_struct!(BlockRepresentation { id, name, mesh_url, tags, lod, description, attributes });";
if(before.split(anchor).length!==2||before.split(field).length!==2||oldRetire.split(retirement).length!==2||before.includes("struct BlockBrepSource"))throw Error("shared row binding anchors changed");
const source=String.raw`/// 🧊️ Exact bounded Semio BRep origin accompanying a separately derived mesh.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-serde"), derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "test-serde"), serde(rename_all = "camelCase"))]
pub struct BlockBrepSource {
    pub schema: String,
    pub source_id: String,
    pub unit: String,
    pub frame: String,
    pub pack_base64: String,
}

`;
const after=before.replace(anchor,source+anchor).replace(field,'    pub mesh_url: Option<String>,\n    #[value(default, skip_serializing_if = "Option::is_none")]\n    #[cfg_attr(any(test, feature = "test-serde"), serde(default, skip_serializing_if = "Option::is_none"))]\n    pub source: Option<BlockBrepSource>,\n    #[value(default)]\n');
const nextRetire=oldRetire.replace("BlockCompatibilityRule, BlockRepresentation,","BlockCompatibilityRule, BlockBrepSource, BlockRepresentation,").replace(retirement,'semio_framework_value::artifact_retire_struct!(BlockBrepSource { schema, source_id, unit, frame, pack_base64 });\nsemio_framework_value::artifact_retire_struct!(BlockRepresentation { id, name, mesh_url, source, tags, lod, description, attributes });');
const out=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/brep-row-binding-fragment.patch");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,createPatch(file,before,after,"live","proposed")+createPatch(retire,oldRetire,nextRetire,"live","proposed"));console.log(`staged incomplete fragment ${out}`);
