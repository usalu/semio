"use strict";
const fs=require("node:fs"),path=require("node:path"),assert=require("node:assert/strict"),Ajv=require("ajv"),{DatabaseSync}=require("node:sqlite");
const root="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/";
const files=[root+"🩺️why-not-ready/🔣️.json",root+"🩺️why-not-ready/🦀️.rs",root+"⌨️command/🦀️.rs",root+"🩺️why-not-ready/🧪️tests/🦀️.rs"];
const original=Object.fromEntries(files.map(f=>[f,fs.readFileSync(f,"utf8")])),output={...original};
function edit(file,before,after){assert.equal(output[file].split(before).length,2,"source drift "+file+" "+before);output[file]=output[file].replace(before,after)}
let [json,rust,command,tests]=files;
edit(json,'      "observation-limit"\n','      "observation-limit",\n      "policy-roster-missing",\n      "policy-roster-invalid"\n');
edit(json,'  "no-store": {"en":','  "policy-roster-missing": {"en": "The fleet roster deadline policy is missing. Update the repository executable.", "de": "Die Fristenrichtlinie für das Flottenverzeichnis fehlt. Aktualisiere das Repository-Programm."},\n  "policy-roster-invalid": {"en": "The fleet roster deadline policy is invalid. Update the repository executable.", "de": "Die Fristenrichtlinie für das Flottenverzeichnis ist ungültig. Aktualisiere das Repository-Programm."},\n  "no-store": {"en":');
const before='pub(super) fn roster_deadline() -> Duration {\n    Duration::from_millis(SCHEMA["policy"]["roster"]["deadlineMilliseconds"].as_u64().expect("bounded roster observation"))\n}';
const after=`#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RosterPolicyError { Missing, Invalid }

impl RosterPolicyError {
    pub(super) fn code(self) -> &'static str {
        match self { Self::Missing => "policy-roster-missing", Self::Invalid => "policy-roster-invalid" }
    }
}

fn roster_deadline_from(schema: &Value) -> Result<Duration, RosterPolicyError> {
    let value = schema.pointer("/policy/roster/deadlineMilliseconds").ok_or(RosterPolicyError::Missing)?;
    let millis = value.as_u64().filter(|value| *value > 0).ok_or(RosterPolicyError::Invalid)?;
    let duration = Duration::from_millis(millis);
    Instant::now().checked_add(duration).ok_or(RosterPolicyError::Invalid)?;
    Ok(duration)
}

pub(super) fn roster_deadline() -> Result<Duration, RosterPolicyError> {
    roster_deadline_from(&SCHEMA)
}`;
edit(rust,before,after);
edit(rust,'    let deadline = Instant::now() + roster_deadline();','    let duration = roster_deadline().map_err(RosterPolicyError::code)?;\n    let deadline = Instant::now().checked_add(duration).ok_or(RosterPolicyError::Invalid.code())?;');
edit(command,'    let requested = worker.map(str::to_owned);\n    let workers = readers::native::store_gate::read_with_deadline(readiness::roster_deadline(), None, move || readiness::read(&store, requested.as_deref(), session_store::now));','    let duration = match readiness::roster_deadline() {\n        Ok(duration) => duration,\n        Err(error) => return readiness::emit(&[], Some(error.code()), worker, language, json),\n    };\n    let requested = worker.map(str::to_owned);\n    let workers = readers::native::store_gate::read_with_deadline(duration, None, move || readiness::read(&store, requested.as_deref(), session_store::now));');
edit(tests,'assert!(super::roster_deadline() > super::super::readers::native::store_gate::deadline());','assert!(super::roster_deadline().unwrap() > super::super::readers::native::store_gate::deadline());');
output[tests]+=`
#[test]
fn roster_policy_refuses_missing_and_invalid_without_a_fallback() {
    use super::{roster_deadline_from, RosterPolicyError};
    assert_eq!(roster_deadline_from(&json!({"policy":{"roster":{"deadlineMilliseconds":15000}}})), Ok(std::time::Duration::from_millis(15000)));
    assert_eq!(roster_deadline_from(&json!({"policy":{}})), Err(RosterPolicyError::Missing));
    for value in [json!(null), json!(0), json!(-1), json!(1.5), json!("15000")] {
        assert_eq!(roster_deadline_from(&json!({"policy":{"roster":{"deadlineMilliseconds":value}}})), Err(RosterPolicyError::Invalid));
    }
    for code in ["policy-roster-missing", "policy-roster-invalid"] {
        assert_eq!(report(&[], Some(code))["error"], code);
        for language in super::LANGUAGES { assert!(!super::text(&super::SCHEMA["errors"][code][language]).is_empty()); }
    }
}
`;
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,"fleet-roster-policy-cases.json"),"utf8"));
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,"fleet-roster-policy-cases.schema.json"),"utf8"));
const ajv=new Ajv({strict:false});const valid=ajv.compile(schema);assert.ok(valid(fixture),JSON.stringify(valid.errors));
const reportSchema=JSON.parse(output[json]);reportSchema.$ref="#/definitions/Report";const validReport=ajv.compile(reportSchema);
for(const code of ["policy-roster-missing","policy-roster-invalid","no-store"]){
 assert.ok(validReport({version:1,workers:[],error:code}),JSON.stringify(validReport.errors));
 for(const lang of ["en","de"])assert.ok(reportSchema.errors[code][lang].length>0)
}
const db=new DatabaseSync(":memory:");db.exec("create table rows(name text,store integer,policy text,expected text,calls integer)");
for(const row of fixture.rows)db.prepare("insert into rows values(?,?,?,?,?)").run(row.name,row.store?1:0,JSON.stringify(row.policy),row.result,row.calls);
const actual=db.prepare(`select name, expected, calls, case when store=0 then 'no-store' when json_type(policy, '$.roster.deadlineMilliseconds') is null then 'policy-roster-missing' when json_type(policy, '$.roster.deadlineMilliseconds') != 'integer' or json_extract(policy, '$.roster.deadlineMilliseconds') <= 0 then 'policy-roster-invalid' else 'observe' end as observed from rows`).all();
for(const row of actual){assert.equal(row.observed,row.expected,row.name);let calls=0;if(row.observed==="observe")calls++;assert.equal(calls,row.calls,row.name)}
assert.ok(output[command].indexOf('Some("no-store")') < output[command].indexOf("match readiness::roster_deadline()"));
assert.ok(output[command].indexOf("match readiness::roster_deadline()") < output[command].indexOf("read_with_deadline(duration"));
assert.ok(output[rust].indexOf("let duration = roster_deadline()") < output[rust].indexOf("roster::ROSTER_FLIGHT.acquire"));
console.log("checked exact anchors, bilingual JSON report schema (AJV), nine neutral cases and independent SQLite/no-roster model");
if(process.argv.includes("--emit-patch")){
 const {createTwoFilesPatch}=require("diff");const patch=files.map(f=>createTwoFilesPatch("a/"+f,"b/"+f,original[f],output[f],"","",{context:3})).join("");
 const destination=path.join(__dirname,"🗑️generated","fleet-roster-policy.patch");fs.writeFileSync(destination,patch,{flag:"wx"});console.log("wrote "+destination)
}

if(process.argv.includes("--parse")){
 const {spawnSync}=require("node:child_process");
 const rustup=process.env.HOME+"/.cargo/bin/rustup";
 const run=(source,label,check)=>{const args=["run","nightly-2026-07-20","rustc","--edition=2021",...check?["--test","-Zno-codegen"]:["-Zparse-crate-root-only=yes"],"-"];const result=spawnSync(rustup,args,{input:source,encoding:"utf8",maxBuffer:1048576});assert.equal(result.status,0,label+": "+result.stderr);};
 for(const file of [rust,command,tests])run(output[file],file,false);
 const stub=`use std::time::{Duration,Instant};
 struct Value { present: bool, number: Option<u64> }
 impl Value { fn pointer(&self,_: &str)->Option<&Self>{if self.present {Some(self)}else{None}} fn as_u64(&self)->Option<u64>{self.number} }
 `+after.replaceAll("pub(super) ","")+ `
 static SCHEMA: Value = Value { present: true, number: Some(15000) };
 #[test] fn semantics(){assert_eq!(roster_deadline_from(&Value{present:false,number:None}),Err(RosterPolicyError::Missing));assert_eq!(roster_deadline_from(&Value{present:true,number:Some(0)}),Err(RosterPolicyError::Invalid));assert_eq!(roster_deadline_from(&SCHEMA),Ok(Duration::from_millis(15000)));}`;
 run(stub,"exact roster function with typed stub",true);
 console.log("pinned Rust parser: three transformed files; typed no-codegen exact function and test");
}

if(process.argv.includes("--apply")){
 assert.ok(process.argv.includes("--parse"),"parse verification required");
 for(const file of files)assert.equal(fs.readFileSync(file,"utf8"),original[file],"source changed during check: "+file);
 for(const file of files)fs.writeFileSync(file,output[file]);
 console.log("mounted checked roster policy change: "+files.length+" files");
}
