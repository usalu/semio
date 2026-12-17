import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🧬️schema/📸️snapshot/📐️document-records/🦀️.rs',s=>{
 let a='/// 🧱️ The declared material of a workpiece;';let i=s.indexOf(a);if(i<0)throw Error('profile enum');let def=`/// 🔥 The installed physical process for an edge-to-edge through cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
pub enum ProfileProcess { Plasma, FiberLaser, OxyFuel, AbrasiveWaterjet }
impl ProfileProcess {
    /// 🏷️ Stable process token used by catalogs and archives.
    pub const fn key(self) -> &'static str { match self { Self::Plasma => "plasma", Self::FiberLaser => "fiberLaser", Self::OxyFuel => "oxyFuel", Self::AbrasiveWaterjet => "abrasiveWaterjet" } }
    /// 📖️ Reads a physical process token.
    pub fn from_key(key: &str) -> Option<Self> { match key { "plasma" => Some(Self::Plasma), "fiberLaser" => Some(Self::FiberLaser), "oxyFuel" => Some(Self::OxyFuel), "abrasiveWaterjet" => Some(Self::AbrasiveWaterjet), _ => None } }
}
impl semio_framework_pack_json::JsonNativeBorrow for ProfileProcess {
    fn json_node<'a>(&'a self, mode: u8, context: &'a dyn semio_framework_pack_json::JsonBorrowContext) -> Result<semio_framework_pack_json::JsonWriteNode<'a>, semio_framework_value::ValueError> { semio_framework_pack_json::JsonNativeBorrow::json_node(self.key(), mode, context) }
}
impl semio_framework_value::ToValue for ProfileProcess { fn to_value(&self) -> semio_framework_value::DslValue { semio_framework_value::DslValue::String(self.key().into()) } }
impl semio_framework_value::FromValue for ProfileProcess { fn from_value(value: semio_framework_value::DslValue) -> Result<Self,semio_framework_value::ValueError> { value.as_str().and_then(Self::from_key).ok_or_else(||semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,"unknown profile process")) } }

`;s=s.slice(0,i)+def+s.slice(i);
 s=rep(s,'    /// 🕳️ An annular cutter extracts a cylindrical core through a declared material.','    /// 🔥 A directed straight through cut with its installed nozzle and process.\n    ThroughProfile { process: ProfileProcess, edge_start: bool, kerf: f64, nozzle_diameter: f64, standoff: f64, max_standoff: f64, max_thickness: f64, max_length: f64, path: [[f64; 2]; 2], pose: Pose },\n    /// 🕳️ An annular cutter extracts a cylindrical core through a declared material.');
 s=rep(s,'            ProcessMeasure::AnnularDrill { .. } => "annularDrill",','            ProcessMeasure::AnnularDrill { .. } => "annularDrill",\n            ProcessMeasure::ThroughProfile { .. } => "throughProfile",');return rep(s,' | ProcessMeasure::AnnularDrill { pose, .. } => pose,',' | ProcessMeasure::AnnularDrill { pose, .. } | ProcessMeasure::ThroughProfile { pose, .. } => pose,');
});
await edit('🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs',s=>{
 s=rep(s,'use super::document_records::{ProcessMeasure, StockMaterial, WorkingSolid};','use super::document_records::{ProcessMeasure, ProfileProcess, StockMaterial, WorkingSolid};');
 s=rep(s,'    /// 🕳️ Cutter diameter, wall and stroke parameters for an exact declared material.','    /// 🔥 Process, ignition mode, nozzle and pass-capacity parameter ids.\n    ThroughProfile { process: ProfileProcess, edge_start: bool, kerf: String, nozzle_diameter: String, standoff: String, max_standoff: String, max_thickness: String, max_length: String },\n    /// 🕳️ Cutter diameter, wall and stroke parameters for an exact declared material.');
 let a='            Self::AnnularDrill { diameter';let i=s.indexOf(a);if(i<0)throw Error('requirements');s=s.slice(0,i)+'            Self::ThroughProfile { kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length, .. } => vec![(kerf, Length), (nozzle_diameter, Length), (standoff, Length), (max_standoff, Length), (max_thickness, Length), (max_length, Length)],\n'+s.slice(i);
 s=rep(s,'    AnnularDrill,\n','    AnnularDrill,\n    ThroughProfile,\n');return rep(s,'            MeasureRecipe::AnnularDrill { .. } => MeasureKind::AnnularDrill,','            MeasureRecipe::AnnularDrill { .. } => MeasureKind::AnnularDrill,\n            MeasureRecipe::ThroughProfile { .. } => MeasureKind::ThroughProfile,');
});
await edit('🧬️schema/💡️inferences/🦀️.rs',s=>{let a='        MeasureRecipe::AnnularDrill { diameter';let i=s.indexOf(a);if(i<0)throw Error('builder');s=s.slice(0,i)+'        MeasureRecipe::ThroughProfile { process, edge_start, kerf, nozzle_diameter, standoff, max_standoff, max_thickness, max_length } => ProcessMeasure::ThroughProfile { process: *process, edge_start: *edge_start, kerf: value(kerf), nozzle_diameter: value(nozzle_diameter), standoff: value(standoff), max_standoff: value(max_standoff), max_thickness: value(max_thickness), max_length: value(max_length), path: [[0.0; 2]; 2], pose: Pose::default() },\n'+s.slice(i);return rep(s,' | ProcessMeasure::AnnularDrill { pose, .. } => pose,',' | ProcessMeasure::AnnularDrill { pose, .. } | ProcessMeasure::ThroughProfile { pose, .. } => pose,');});
await edit('🧬️schema/💡️inferences/🔥️through-profile/🦀️.rs',s=>rep(s,'use semio_s_artifact_process_process3d_model::snapshot::Pose;\n\n/// 🔥 The physical cutting process remains distinct from its geometric result.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum ProfileProcess { Plasma, FiberLaser, OxyFuel, AbrasiveWaterjet }','use semio_s_artifact_process_process3d_model::snapshot::Pose;\n\npub use semio_s_artifact_process_process3d_model::snapshot::ProfileProcess;'));
await fs.writeFile(new URL('./profile-model.patch',import.meta.url),patches.join(''));console.log('profile model staged');
