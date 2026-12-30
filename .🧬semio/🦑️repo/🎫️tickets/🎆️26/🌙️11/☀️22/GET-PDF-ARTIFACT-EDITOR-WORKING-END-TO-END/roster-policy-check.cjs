const fs=require("fs"),path=require("path"),cp=require("child_process"),assert=require("assert");
const Ajv=require("ajv");
const dir=__dirname, cases=JSON.parse(fs.readFileSync(path.join(dir,"roster-policy-cases.json"),"utf8")).cases;
const source=fs.readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🩺️why-not-ready/🦀️.rs","utf8");
const start=source.indexOf("#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub(super) enum RosterPolicyError");
const end=source.indexOf("\n/// ⌛️",start);
assert(start>=0&&end>start,"could not extract present helper");
const helper=source.slice(start,end).replaceAll("pub(super) ","");
const valid=new Ajv().compile({type:"integer",minimum:1,maximum:Number.MAX_SAFE_INTEGER});
const inputs=cases.map(({schema})=>{let v=schema?.policy?.roster?.deadlineMilliseconds;return v===undefined?"Value(false,None)":typeof v==="number"&&Number.isSafeInteger(v)&&v>=0?"Value(true,Some("+v+"))":"Value(true,None)"});
const code=`use std::time::{Duration,Instant};
struct Value(bool,Option<u64>);
impl Value {
 fn pointer(&self, _: &str) -> Option<&Self> { self.0.then_some(self) }
 fn as_u64(&self) -> Option<u64> { self.1 }
}
${helper}
fn main() {
 for schema in [${inputs.join(",")}] {
  match roster_deadline_from(&schema) { Ok(d) => println!("{}",d.as_millis()), Err(e) => println!("{}",e.code()) }
 }
}`;
const generated=path.join(dir,"🗑️generated"),file=path.join(generated,"roster-policy-extracted.rs"),bin=path.join(generated,"roster-policy-check");
fs.mkdirSync(generated,{recursive:true});
try {
 fs.writeFileSync(file,code);
 let compile=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--crate-name","roster_policy_check",file,"-o",bin],{encoding:"utf8"});
 if(compile.status!==0)throw Error(compile.stderr);
 let run=cp.spawnSync(bin,[],{encoding:"utf8"});if(run.status!==0)throw Error(run.stderr);
 let actual=run.stdout.trim().split("\n");
 for(let i=0;i<cases.length;i++) {
  let c=cases[i],v=c.schema?.policy?.roster?.deadlineMilliseconds;
  let oracle=v===undefined?"policy-roster-missing":valid(v)?String(v):"policy-roster-invalid";
  assert.strictEqual(oracle,c.expected,c.name+" independent AJV oracle");
  assert.strictEqual(actual[i],c.expected,c.name+" extracted Rust");
  console.log(c.name+": "+actual[i]);
 }
} finally { for(const f of [file,bin])fs.rmSync(f,{force:true});try{fs.rmdirSync(generated)}catch{} }
