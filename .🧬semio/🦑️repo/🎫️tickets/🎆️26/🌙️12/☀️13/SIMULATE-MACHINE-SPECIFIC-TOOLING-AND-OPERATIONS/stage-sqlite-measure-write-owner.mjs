import assert from "node:assert/strict";const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/",source=root+"📸️snapshot/🦀️.rs",owner=root+"🛠️projection/🦀️.rs",target=root+"🛠️projection/📐️measures/🦀️.rs";let before=await Bun.file(source).text(),ownerBefore=await Bun.file(owner).text();assert(!await Bun.file(target).exists());let s=before,o=ownerBefore;const start=s.indexOf("        match &step.measure {"),end=s.indexOf("\n        }\n        out.checkpoint_total(total)?;",start);assert(start>=0&&end>start);let block=s.slice(start,end+10);assert(block.endsWith("\n        }"));block=block.replace("match &step.measure {","match value {").replaceAll("put(&mut out, ","writer.put(").replaceAll("put(&mut out,","writer.put(").replaceAll("solid(&mut out, ","writer.solid(").replaceAll("crate::snapshot::StockMaterial", "StockMaterial");assert(!block.includes("&mut out"));
const n=`//! 📐️ Typed Process3D measure rows in their physical SQLite table order.
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_s_artifact_process_process3d_records::document_records::{ProcessMeasure,StockMaterial,WorkingSolid};
use crate::store::sqlite_snapshot::artifact::Cell;
pub const ROUTED_MEASURE_TABLE:usize=40;pub const ROUTED_POINT_TABLE:usize=41;
/// 🪶️ Paid insertion and nested-solid operations supplied by the owning projection.
pub trait MeasureWriter {fn put(&mut self,table:usize,cells:&[Cell<'_>])->Result<i64,ValueError>;fn solid(&mut self,value:&WorkingSolid)->Result<i64,ValueError>;}
fn ordinal(value:usize)->Result<i64,ValueError>{i64::try_from(value).map_err(|_|ValueError::new(ValueRefusalKind::WorkLimit,"Process3d ordinal overflow"))}
/// 🧮️ Emits one durable measure using the owner's exact table and float handling.
pub fn write_measure(writer:&mut impl MeasureWriter,measure:i64,value:&ProcessMeasure)->Result<(),ValueError>{
${block}
Ok(())
}
`;
s=s.slice(0,start)+"        process3d_sqlite_recipes::measures::write_measure(&mut MeasureWriterImpl(&mut out),measure,&step.measure)?;"+s.slice(end+10);const routed="const ROUTED_MEASURE_TABLE: usize = 40;\nconst ROUTED_POINT_TABLE: usize = 41;";assert.equal(s.split(routed).length,2);s=s.replace(routed,"use process3d_sqlite_recipes::measures::{ROUTED_MEASURE_TABLE, ROUTED_POINT_TABLE};");const anchor="fn pose(out: &mut Projection<'_, '_>, table: usize, owner: i64, value: &Pose) -> Result<(), ValueError> {";assert.equal(s.split(anchor).length,2);s=s.replace(anchor,`struct MeasureWriterImpl<'a,'b,'c>(&'a mut Projection<'b,'c>);
impl process3d_sqlite_recipes::measures::MeasureWriter for MeasureWriterImpl<'_,'_,'_> {
 fn put(&mut self,table:usize,cells:&[Cell<'_>])->Result<i64,ValueError>{put(self.0,table,cells)}
 fn solid(&mut self,value:&WorkingSolid)->Result<i64,ValueError>{solid(self.0,value)}
}
`+anchor);o+='\n#[path="📐️measures/🦀️.rs"]\npub mod measures;\n';
for(const [p,a] of [[source,s],[owner,o],[target,n]]){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}assert(!Bun.argv.includes("--apply"));export const plannedEdits=[[source,before,s],[owner,ownerBefore,o],[target,null,n]];console.log("Measure write projection staged: "+(Buffer.byteLength(before)-Buffer.byteLength(s))+" bytes removed from model; new path bytes "+Buffer.byteLength(process.cwd()+"/"+target));
