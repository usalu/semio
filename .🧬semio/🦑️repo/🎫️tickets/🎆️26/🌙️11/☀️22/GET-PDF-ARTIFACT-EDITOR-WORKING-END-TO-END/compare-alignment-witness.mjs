import { readFileSync, writeFileSync, mkdtempSync, rmSync, mkdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { strict as assert } from "node:assert";
const root = new URL("../../../../../../../", import.meta.url);
const ticket = fileURLToPath(new URL(".", import.meta.url));
const file = fileURLToPath(new URL("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🆚️compare/🧮️diff/🦀️.rs", root));
const fixturePath = join(ticket, "compare-alignment-vectors.json");
const fixture = JSON.parse(readFileSync(fixturePath, "utf8"));
function similarity(a,b) {
  if (!a.length && !b.length) return 1;
  const count = xs => xs.reduce((m,x) => m.set(x,(m.get(x)??0)+1),new Map());
  const x = count(a), y = count(b);
  let shared = 0;
  for (const [word,n] of x) shared += Math.min(n,y.get(word)??0);
  return 2*shared/(a.length+b.length);
}
function reference(a,b) {
  const best = Array.from({length:a.length+1},()=>Array(b.length+1).fill(0));
  const score = a.map(x=>b.map(y=>similarity(x,y)));
  for(let i=0;i<a.length;i++)for(let j=0;j<b.length;j++)
    best[i+1][j+1]=Math.max(score[i][j]>=0.3 ? best[i][j]+score[i][j] : 0,best[i][j+1],best[i+1][j]);
  let i=a.length,j=b.length; const out=[];
  while(i||j) {
    if(i&&j&&score[i-1][j-1]>=0.3&&best[i][j]===best[i-1][j-1]+score[i-1][j-1]) {out.push([--i,--j]);}
    else if(j&&(!i||best[i][j]===best[i][j-1])) {out.push([null,--j]);}
    else out.push([--i,null]);
  }
  return out.reverse();
}
const encode = pages => pages.length ? pages.map(page=>page.length ? page.join(",") : "-").join("|") : "~";
const cases=[...fixture.cases];
const pages=[[],["a"],["b"],["a","a"],["a","b"]];
let seed=918273;
const random=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed};
for(let n=0;n<200;n++) {
 const make=()=>Array.from({length:random()%5},()=>pages[random()%pages.length]);
 cases.push({name:"generated-"+n,earlier:make(),current:make()});
}
const rust = String.raw`
use std::io::{self, BufRead};
fn pages(text:&str)->Vec<Vec<Word>> {
    if text=="~" {return Vec::new()}
    text.split('|').enumerate().map(|(p,row)|if row=="-" {Vec::new()} else {
        row.split(',').enumerate().map(|(i,w)|Word{text:w.to_string(),object:format!("p{p}:w{i}")}).collect()
    }).collect()
}
fn main(){
 for line in io::stdin().lock().lines(){
  let line=line.unwrap(); let mut parts=line.split('\t');
  let earlier=pages(parts.next().unwrap()); let current=pages(parts.next().unwrap());
  let n=earlier.len(); let mut c=Comparison::new(earlier,current);
  assert_eq!(c.stage(),"align-pages");
  for i in 0..n {assert!(c.step().is_none());assert_eq!(c.progress().0,i+1);assert_eq!(c.stage(),"align-pages");}
  assert!(c.step().is_none());assert_eq!(c.stage(),"compare-words");
  let pairs=c.aligned().iter().map(|(a,b)|format!("{}:{}",a.map_or("-".into(),|x|x.to_string()),b.map_or("-".into(),|x|x.to_string()))).collect::<Vec<_>>().join(",");
  let result=loop {if let Some(value)=c.step(){break value;}};
  assert_eq!(result.omitted,0);
  println!("{}\t{:?}",pairs,result.changes);
 }
}`;
const generated=join(ticket,"🗑️generated");
mkdirSync(generated,{recursive:true});
const temp=mkdtempSync(join(generated,"compare-align-"));
try {
 const binary=join(temp,process.platform==="win32"?"align.exe":"align");
 const built=spawnSync("rustc",["--edition=2021","-o",binary,"-"],{input:readFileSync(file,"utf8")+"\n"+rust,encoding:"utf8"});
 assert.equal(built.status,0,built.stderr);
 const input=cases.map(x=>encode(x.earlier)+"\t"+encode(x.current)).join("\n")+"\n";
 const run=spawnSync(binary,[],{input,encoding:"utf8",maxBuffer:10_000_000});
 assert.equal(run.status,0,run.stderr);
 const actualLines=run.stdout.trimEnd().split("\n");
 const lines=actualLines.map(line=>line.replace(/, navigation_page: (?:None|Some\(\d+\))/g,""));
 assert.equal(lines.length,cases.length);
 for(let i=0;i<cases.length;i++) {
   const expected=reference(cases[i].earlier,cases[i].current).map(([a,b])=>(a??"-")+":"+(b??"-")).join(",");
   assert.equal(lines[i].split("\t")[0],expected,cases[i].name);
   let last=null;const expectedAnchors=[];
   for(const [old,page] of reference(cases[i].earlier,cases[i].current)){if(page!==null)last=page;if(old!==null&&page===null)expectedAnchors.push([old,last??(cases[i].current.length?0:null)]);}
   const actualAnchors=[...actualLines[i].matchAll(/kind: PageRemoved, earlier_page: Some\((\d+)\), page: None, navigation_page: (None|Some\((\d+)\))/g)].map(match=>[Number(match[1]),match[2]==="None"?null:Number(match[3])]);
   assert.deepEqual(actualAnchors,expectedAnchors,cases[i].name+" removed-page anchors");
 }
 if(process.argv.includes("--capture")) {
   fixture.baseline=lines;
   writeFileSync(fixturePath,JSON.stringify(fixture,null,2)+"\n");
 } else assert.deepEqual(lines,fixture.baseline,"full Rust comparison output changed");
 const tests=join(temp,process.platform==="win32"?"align-tests.exe":"align-tests");
 const testBuild=spawnSync("rustc",["--edition=2021","--crate-name","compare_alignment","--test",file,"-o",tests],{encoding:"utf8"});
 assert.equal(testBuild.status,0,testBuild.stderr);
 const checked=spawnSync(tests,[],{encoding:"utf8"});
 assert.equal(checked.status,0,checked.stderr+checked.stdout);
 console.log("Alignment: "+cases.length+" neutral cases match the independent JS reference, original Rust output, and stepped progress; actual alignment unit test passed.");
} finally {rmSync(temp,{recursive:true,force:true});}
