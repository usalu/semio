const f=require("node:fs"),p=require("node:path"),cp=require("node:child_process"),a=require("node:assert/strict");
const [lineCounter, candidate] = process.argv.slice(2);
const area=p.join(__dirname,"🗑️generated","bpaths"), src=p.join(area,"run.rs"), runner=p.join(area,"size");
const fixture=JSON.parse(f.readFileSync(p.join(__dirname,"broker-module-path-cases.json"),"utf8"));
f.mkdirSync(area,{recursive:true});
for (const sample of fixture) {
  const dir=p.join(area,sample.id);
  for (const [name,text] of Object.entries(sample.files)) {
    const path=p.join(dir,name);
    f.mkdirSync(p.dirname(path),{recursive:true});
    f.writeFileSync(path,text);
  }
  const emit=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021","--crate-type=lib","--emit=dep-info=actual.d","-Awarnings",sample.root],{cwd:dir,encoding:"utf8"});
  if (emit.status!==0) throw Error(sample.id+" compiler: "+emit.stderr);
  const first=f.readFileSync(p.join(dir,"actual.d"),"utf8").split("\n")[0];
  const reached=[...new Set(first.split(/:\s/,2)[1].trim().split(/\s+/).map(file=>p.posix.normalize(file.replaceAll("\\","/"))))].sort();
  a.deepEqual(reached,sample.reached,sample.id+" rustc source membership");
}
const target=p.resolve(candidate||lineCounter);
f.writeFileSync(src,"#[path = "+JSON.stringify(target.replaceAll("\\","/"))+"] mod lines;\nfn main(){ for path in std::env::args().skip(1) { println!(\"{}\", lines::source_lines(&path, &[\"target\", \"node_modules\", \"dist\", \".git\"], \".rs\", \"Cargo.toml\")); } }\n");
const build=cp.spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",runner],{stdio:"inherit"});
if (build.status!==0) throw Error("counter build returned "+build.status);
const observed=cp.execFileSync(runner,fixture.map(sample=>p.join(area,sample.id,sample.root)),{encoding:"utf8"}).trim().split("\n").map(Number);
const expected=fixture.map(sample=>sample.reached.reduce((sum,name)=>sum+sample.files[name].split("\n").length-1,0));
const rows=fixture.map((sample,index)=>({id:sample.id,expected:expected[index],counter:observed[index]}));
console.log(JSON.stringify(rows));
if(candidate) a.deepEqual(observed,expected);
else a.ok(rows.some(row=>row.counter!==row.expected),"expected the independent regression witness to fail before the change");
