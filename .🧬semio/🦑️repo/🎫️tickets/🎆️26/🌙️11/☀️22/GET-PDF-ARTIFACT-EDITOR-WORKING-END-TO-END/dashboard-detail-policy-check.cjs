const fs=require("fs"),path=require("path"),assert=require("assert"),cp=require("child_process"),Ajv=require("ajv");
const cases=JSON.parse(fs.readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📊️fleet/📂️store/detail-policy.json","utf8")).cases;
const source=fs.readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/📊️fleet/📂️store/🦀️.rs","utf8");
const start=source.indexOf("fn checked_detail<"),end=source.indexOf("\n\n",start);
assert(start>=0&&end>start,"dashboard detail guard is absent");
const helper=source.slice(start,end);
const code=`use std::io;
${helper}
fn main() {
 for valid in [true,false] {
  let mut reads=0;
  let result=checked_detail(|| if valid {Ok(())} else {Err(io::Error::new(io::ErrorKind::InvalidData,"bad policy"))}, || {reads+=1; Some(())});
  println!("{} {}",if result.is_err() {"unavailable"} else {"detail"}, reads);
 }
}`;
const generated=path.join(__dirname,"🗑️generated"),file=path.join(generated,"dashboard-detail-check.rs"),bin=path.join(generated,"dashboard-detail-check");
fs.mkdirSync(generated,{recursive:true});
try {
 fs.writeFileSync(file,code);
 let built=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--crate-name","dashboard_detail_check",file,"-o",bin],{encoding:"utf8"});if(built.status!==0)throw Error(built.stderr);
 let run=cp.spawnSync(bin,[],{encoding:"utf8"});if(run.status!==0)throw Error(run.stderr);
 let output=run.stdout.trim().split("\n");
 let valid=new Ajv().compile({const:true});
 cases.forEach((c,i)=>{let expected=valid(c.valid)?"detail":"unavailable",reads=valid(c.valid)?1:0;assert.equal(c.expected,expected);assert.equal(c.reads,reads);assert.equal(output[i],expected+" "+reads);console.log(output[i])});
} finally { for(const f of [file,bin])fs.rmSync(f,{force:true});try{fs.rmdirSync(generated)}catch{} }
