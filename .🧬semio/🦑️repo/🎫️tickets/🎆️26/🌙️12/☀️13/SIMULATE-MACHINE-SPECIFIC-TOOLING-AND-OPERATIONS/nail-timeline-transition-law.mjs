import assert from "node:assert/strict";
const [source,output]=process.argv.slice(2);
const rust=await Bun.file(source).text();
const start=rust.indexOf("pub fn step_read_fault("), end=rust.indexOf("\n#[cfg(test)]",start);
assert(start>=0&&end>start);
const front=[
"extern crate self as semio_s_artifact_process_process3d_model;",
"pub mod snapshot {",
"    pub enum ProcessMeasure { NailGunContact { backing_input:String }, Read(String), Other }",
"    impl ProcessMeasure { pub fn lower_input(&self)->Option<&str>{match self{Self::NailGunContact{backing_input}=>Some(backing_input),Self::Read(input)=>Some(input),Self::Other=>None}} }",
"}",
"use snapshot::ProcessMeasure;",
"pub struct ProcessStep { id:String, input:String, enabled:bool, measure:ProcessMeasure }",
"type StepInputFault=(&'static str,String);",
"fn piece_producer(piece:&str)->Option<(&str,usize)>{let (producer,index)=piece.rsplit_once('#')?;Some((producer,index.parse().ok()?))}",
""].join("\n");
const tests=[
"fn step(id:&str,input:&str,measure:ProcessMeasure)->ProcessStep{ProcessStep{id:id.into(),input:input.into(),enabled:true,measure}}",
"fn split()->ProcessStep{step(\"split\",\"stock\",ProcessMeasure::Other)}",
"fn nail(backing:&str)->ProcessStep{step(\"nail\",\"split#0\",ProcessMeasure::NailGunContact{backing_input:backing.into()})}",
"fn consume(input:&str)->ProcessStep{step(\"consume\",input,ProcessMeasure::Other)}",
"fn read(input:&str)->ProcessStep{step(\"borrow\",\"split#0\",ProcessMeasure::Read(input.into()))}",
"#[test] fn paired_input_timeline_is_consuming_and_temporal(){",
"    for (steps,expected) in [",
"        (vec![split(),nail(\"split#1\")],None),",
"        (vec![split(),nail(\"split#1\"),consume(\"split#1\")],Some(\"mutation.read-consumed\")),",
"        (vec![split(),consume(\"split#1\"),nail(\"split#1\")],Some(\"mutation.read-consumed\")),",
"        (vec![nail(\"split#1\"),split()],Some(\"mutation.read-producer-missing\")),",
"        (vec![split(),nail(\"split#0\")],Some(\"mutation.read-same-input\")),",
"        (vec![split(),nail(\"split#1\"),read(\"split#1\")],Some(\"mutation.read-consumed\")),",
"        (vec![split(),read(\"split#1\"),consume(\"split#1\")],None),",
"    ] {assert_eq!(step_read_fault(&steps,\"stock\").map(|fault|fault.0),expected);}",
"    let mut disabled=nail(\"split#1\");disabled.enabled=false;",
"    assert!(step_read_fault(&[split(),disabled,consume(\"split#1\")],\"stock\").is_none());",
"}",""].join("\n");
const rustc=process.env.SEMIO_PLACEMENT_RUSTC??Bun.which("rustc");
assert(rustc);
const built=Bun.spawnSync([rustc,"--edition","2024","--test","-o",output,"-"],{stdin:Buffer.from(front+rust.slice(start,end)+"\n"+tests),stdout:"pipe",stderr:"pipe"});
assert.equal(built.exitCode,0,built.stderr.toString());
const law=Bun.spawnSync([output],{stdout:"pipe",stderr:"pipe"});
assert.equal(law.exitCode,0,law.stdout.toString()+law.stderr.toString());
console.log(law.stdout.toString().trim());
console.log("Eight transition assertions used the live step_read_fault body with an isolated step vocabulary.");
