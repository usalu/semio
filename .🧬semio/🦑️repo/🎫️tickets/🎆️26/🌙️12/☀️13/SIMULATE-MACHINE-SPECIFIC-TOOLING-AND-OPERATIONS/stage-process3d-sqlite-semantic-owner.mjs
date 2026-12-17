import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";

const artifact="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d";
const root=artifact+"/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite";
const current=root+"/📸️snapshot/🧮️semantic/🦀️.rs",owner=root+"/🛠️projection/🦀️.rs";
const target=root+"/🛠️projection/🧮️semantic/🦀️.rs";
const prefix=globalThis.process3dSqliteSemanticPrefix;
const base=path=>prefix?.get(path)??readFile(path,"utf8");
const once=(value,anchor,replacement)=>{
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
};
function range(value,start,end) {
    const a=value.indexOf(start),b=value.indexOf(end,a);
    assert(a>=0&&b>a);
    return value.slice(a,b);
}
const before=await base(current);
const check=range(before,"trait Check{","struct Encode<");
const encode=range(before,"struct Encode<","struct Cells<");
const cells=range(before,"struct Cells<","pub(super) fn owned(");
const owned=range(before,"pub(super) fn owned(","fn en<");
const borrowed=before.slice(before.indexOf("fn en<"));
assert(borrowed.startsWith("fn en<"));
const publicChecks=check.replace("trait Check{","pub trait Check{");
let publicCells=once(cells,"struct Cells<","pub struct Cells<");
publicCells=once(publicCells,"impl<C:Check> Cells<'_,C>{","impl<'a,C:Check> Cells<'a,C>{\n pub fn new(control:&'a mut C,maximum:usize)->Self{Self{control,bytes:0,maximum}}");
publicCells=publicCells.replace(/^ fn /gm," pub fn ");
const parentImports=`//! 🧮️ Counts authored Process3D snapshot cells before native owner construction.
use super::*;
use process3d_sqlite_recipes::semantic::{Cells, Check};
pub(super) use process3d_sqlite_recipes::semantic::borrowed;

`;
const targetImports=`//! 🧮️ Counts persisted SQL cell bytes directly from borrowed Process3D records.
use semio_framework_dsl_record::{FieldValue as F, RecordValue as R};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_s_artifact_process_process3d_records::document_records::{Pose, WorkingSolid};
use semio_s_artifact_process_process3d_records::machines_and_catalogs::{Comparison, ParameterUnit, PlacementQuantity, RuleSeverity, StockQuantity};
use crate::catalog::{comparison_name, placement_quantity, quantity, severity_name, unit_name};
use crate::store;

`;
const lowerBorrowed=once(once(borrowed,"pub(super) fn borrowed(","pub fn borrowed("),
    "Cells{control:native,bytes:0,maximum}","Cells::new(native,maximum)");
const parent=parentImports+encode+once(owned,"Cells{control:&mut encode,bytes:0,maximum}","Cells::new(&mut encode,maximum)");
const replacement=targetImports+publicChecks+publicCells+lowerBorrowed;
const oldOwner=await base(owner);
const moduleDecl="\n#[path = \"🧮️semantic/🦀️.rs\"]\npub mod semantic;\n";
assert(!(await Bun.file(target).exists()));
const plannedEdits=[[current,before,parent],[owner,oldOwner,oldOwner.trimEnd()+"\n"+moduleDecl],[target,null,replacement]];
const manifest=root+"/🛠️projection/📦️packages/🦀️rust/Cargo.toml";
const manifestBefore=await base(manifest);
const dependencyLine="semio-framework-value = { workspace = true }";
const lowerDependencies=["semio-framework-dsl-record","semio-framework-value-native-owned"];
plannedEdits.push([manifest,manifestBefore,once(manifestBefore,dependencyLine,lowerDependencies[0]+" = { workspace = true }\n"+dependencyLine+"\n"+lowerDependencies[1]+" = { workspace = true }")]);
for(const path of [artifact+"/Cargo.lock","🌎️hub/Cargo.lock"]){
    const value=await base(path);
    const anchor='name = "semio-s-artifact-process-process3d-sqlite-recipe-projection"\nversion = "0.1.0"\ndependencies = [\n "semio-framework-value",\n';
    plannedEdits.push([path,value,once(value,anchor,anchor.replace(' "semio-framework-value",\n',' "'+lowerDependencies[0]+'",\n "semio-framework-value",\n "'+lowerDependencies[1]+'",\n'))]);
}
for(const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs")){Bun.TOML.parse(value);continue;}
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Process3D borrowed SQLite census moved; "+Buffer.byteLength(borrowed)+" borrowed rule bytes preserved.");
export {plannedEdits};
