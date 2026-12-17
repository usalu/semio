import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite";
const current=root+"/📸️snapshot/🦀️.rs",owner=root+"/🛠️projection/🦀️.rs",target=root+"/🛠️projection/🔣️catalog/🦀️.rs";
const prefix=globalThis.process3dSqliteCatalogPrefix;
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
const columns=range(before,"fn columns(table: usize)","fn ordinal(");
const encode=range(before,"fn operand_variant(","pub(super) fn forecast(");
const stock=range(before,"fn read_quantity(","fn read_operand(");
const decode=range(before,"fn read_placement_quantity(","fn read_text(");
const moved=columns+encode+stock+decode;
const names=[
    "columns","operand_variant","placement_quantity","unit_name","comparison_name","severity_name","quantity",
    "read_quantity","read_placement_quantity","read_unit","read_comparison","read_severity",
];
for(const name of names) assert.equal(moved.split("fn "+name+"(").length,2,name);
const imports=`//! 🪶️ Defines stable relational catalogue and geometry column encodings.
use semio_framework_value::{ValueError, ValueRefusalKind};
use crate::store::sqlite_snapshot::artifact::FloatColumn;
use semio_s_artifact_process_process3d_records::machines_and_catalogs::{
    Comparison, ParameterUnit, PlacementQuantity, RuleOperand, RuleSeverity, StockQuantity,
};
use crate::columns::*;
use crate::measures::{ROUTED_MEASURE_TABLE, ROUTED_POINT_TABLE};

`;
const targetBody=imports+moved.replace(/^fn /gm,"pub fn ");
assert.equal(targetBody.slice(imports.length).replace(/^pub fn /gm,"fn "),moved);
let next=once(once(once(once(before,columns,""),encode,""),stock,""),decode,"");
next=once(next,"use process3d_sqlite_recipes::columns::*;","use process3d_sqlite_recipes::columns::*;\nuse process3d_sqlite_recipes::catalog::{"+names.join(",")+"};");
const oldOwner=await base(owner);
const moduleDecl="\n#[path = \"🔣️catalog/🦀️.rs\"]\npub mod catalog;\n";
assert(!(await Bun.file(target).exists()));
const plannedEdits=[[current,before,next],[owner,oldOwner,oldOwner.trimEnd()+"\n"+moduleDecl],[target,null,targetBody]];
for(const [path,,value] of plannedEdits) {
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Process3D relational catalogue projection moved; "+Buffer.byteLength(moved)+" encoding bytes unchanged.");
export {plannedEdits};
