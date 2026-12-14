import assert from "node:assert/strict";
import { mkdirSync as mkdir, readFileSync as read, writeFileSync as write, mkdtempSync as temp, rmSync as rm } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"bim-build-2302");
const hash=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const inv=read(join(stage,"inventory.json"));assert.equal(hash(inv),"b0a03004cb25a6e229be8fce71775e76b5e74fc077561bf92c59c335e8073f76");
const [path,live,pre]=JSON.parse(inv).find(([p])=>p.endsWith("📤️export-model/🦀️.rs"));
const old=read(join(stage,"objects",pre),"utf8");assert.equal(hash(old),pre);
const at=old.indexOf("    pub fn advance_issued_ifc4_classification_source_step(");
const end=old.indexOf("\n    }",at)+6;
assert.ok(at>=0&&end>at);
const part=old.slice(at,end),bad='!matches!(self.snapshot_format, Some("ifc") | Some("bcf"))';
assert.equal(part.split(bad).length,2);
const guard='!matches!(self.snapshot_format.and_then(schema_of), Some(Schema::Ifc4))';
const after=part.replace(bad,guard),source=old.slice(0,at)+after+old.slice(end);
const schemaFrom=source.indexOf("pub fn schema_of("),schemaTo=source.indexOf("\n}",schemaFrom)+2;
assert.ok(schemaFrom>=0&&schemaTo>schemaFrom);
const expression=after.split("\n").find(l=>l.includes("classification source outside issued export")).trim();
const harness=`
pub enum Schema { Ifc2x3, Ifc4 }
struct ValueError;
impl ValueError { fn invariant(_: &str)->Self{Self} }
${source.slice(schemaFrom,schemaTo)}
struct Work<'a>{snapshot_format:Option<&'a str>,complete:bool,ifc_graph:Option<u8>}
impl Work<'_>{
 fn allowed(&self)->Result<bool,ValueError>{
  ${expression}
  Ok(true)
 }
}
fn main(){
 for format in ["ifc4","bcf"] {assert!(Work{snapshot_format:Some(format),complete:false,ifc_graph:None}.allowed().is_ok());}
 for format in [Some("ifc2x3"),Some("ifc"),Some("json"),None] {assert!(Work{snapshot_format:format,complete:false,ifc_graph:None}.allowed().is_err());}
 for (complete,graph) in [(true,None),(false,Some(1))] {assert!(Work{snapshot_format:Some("ifc4"),complete,ifc_graph:graph}.allowed().is_err());}
 println!("classification admits IFC4 and BCF and denies IFC2X3, invalid format, completion and occupied graph");
}
`;
const dir=temp(join(g,"format-check-")),file=join(dir,"f.rs"),bin=join(dir,process.platform==="win32"?"f.exe":"f");
try{write(file,harness);const run=Bun.spawnSync(["rustc","--edition=2024",file,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(run.exitCode,0);const check=Bun.spawnSync([bin],{stdout:"inherit",stderr:"inherit"});assert.equal(check.exitCode,0);}
finally{rm(dir,{force:true,recursive:true});}
const post=hash(source),out=join(g,"bim-classification-export-format-2304-delta");
const rustfmt=Bun.spawnSync(["rustup","which","rustfmt"]).stdout.toString().trim();
const parsed=Bun.spawnSync([rustfmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"inherit"});assert.equal(parsed.exitCode,0);
mkdir(join(out,"objects"),{recursive:true});write(join(out,"objects",post),source);
const delta=JSON.stringify([[path,live,pre,post]]);write(join(out,"updates.json"),delta);console.log(JSON.stringify({manifest:hash(delta),post,pre}));
