import { readFileSync, writeFileSync, mkdtempSync, rmSync, mkdirSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { strict as assert } from "node:assert";
const root=new URL("../../../../../../../",import.meta.url), ticket=fileURLToPath(new URL(".",import.meta.url));
const file=fileURLToPath(new URL("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🆚️compare/🧮️diff/🦀️.rs",root));
const baseline=join(ticket,"compare-retention-vectors.json");
const word=(text,object)=>({text,object});
const document=(pages)=>pages.map((row,p)=>row.map((text,i)=>word(text, "p"+p+":o"+Math.floor(i/2))));
const alternating=(head)=>Array.from({length:220},(_,i)=>i%2 ? "keep"+i : head+i);
const cases=[
 {name:"empty",earlier:[],current:[]},
 {name:"page-add-remove",earlier:document([["old"],[],["tail"]]),current:document([["new"],["tail"],[]])},
 {name:"ordinary-deletion-anchor",earlier:document([["keep","delete","tail"]]),current:document([["keep","tail"]])},
 ...[119,120,121,122].map(n=>({name:"unicode-boundary-"+n,earlier:document([["same","x"]]),current:document([["same","猫".repeat(n)]])})),
 {name:"object-limit",earlier:document([["common"]]),current:document([["common",...Array.from({length:42},(_,i)=>"w"+i)]])},
 {name:"paginated-omitted",earlier:[],current:document(Array.from({length:105},(_,i)=>["page"+i]))},
 {name:"single-page-omitted",earlier:document([alternating("old")]),current:document([alternating("new")])},
];
function ref(a,b){
 const map=row=>row.reduce((m,w)=>m.set(w.text,(m.get(w.text)||0)+1),new Map());
 const sim=(x,y)=>{if(!x.length&&!y.length)return 1;const l=map(x),r=map(y);let n=0;for(const [k,v] of l)n+=Math.min(v,r.get(k)||0);return 2*n/(x.length+y.length)};
 const scores=a.map(x=>b.map(y=>sim(x,y))),best=Array.from({length:a.length+1},()=>Array(b.length+1).fill(0));
 for(let i=0;i<a.length;i++)for(let j=0;j<b.length;j++)best[i+1][j+1]=Math.max(scores[i][j]>=0.3?best[i][j]+scores[i][j]:0,best[i][j+1],best[i+1][j]);
 let i=a.length,j=b.length,pairs=[];
 while(i||j){if(i&&j&&scores[i-1][j-1]>=0.3&&best[i][j]===best[i-1][j-1]+scores[i-1][j-1])pairs.push([--i,--j]);else if(j&&(!i||best[i][j]===best[i][j-1]))pairs.push([null,--j]);else pairs.push([--i,null]);}
 const changes=[], clip=s=>{let c=Array.from(s);return c.length>120?c.slice(0,120).join("")+"…":s}, joined=words=>clip(words.map(w=>w.text).join(" "));
 const marked=words=>{const out=[];for(const w of words)if(out.at(-1)!==w.object)out.push(w.object);return out.slice(0,16)};
 for(const [x,y] of pairs.reverse()){
   if(x===null){changes.push({kind:"PageAdded",earlier:null,page:y,before:"",after:joined(b[y]),objects:marked(b[y])});continue}
   if(y===null){changes.push({kind:"PageRemoved",earlier:x,page:null,before:joined(a[x]),after:"",objects:[]});continue}
   const oldAll=a[x],newAll=b[y];let prefix=0,suffix=0;while(prefix<oldAll.length&&prefix<newAll.length&&oldAll[prefix].text===newAll[prefix].text)prefix++;
   while(suffix<oldAll.length-prefix&&suffix<newAll.length-prefix&&oldAll[oldAll.length-1-suffix].text===newAll[newAll.length-1-suffix].text)suffix++;
   const old=oldAll.slice(prefix,oldAll.length-suffix), newer=newAll.slice(prefix,newAll.length-suffix), rows=old.length, cols=newer.length;
   const lens=Array.from({length:rows+1},()=>Array(cols+1).fill(0));
   for(let r=rows-1;r>=0;r--)for(let c=cols-1;c>=0;c--)lens[r][c]=old[r].text===newer[c].text?lens[r+1][c+1]+1:Math.max(lens[r+1][c],lens[r][c+1]);
   let r=0,c=0,open=null;const runs=[];
   while(r<rows||c<cols){if(r<rows&&c<cols&&old[r].text===newer[c].text){if(open){runs.push([...open,r,c]);open=null}r++;c++;continue}open??=[r,c];if(c===cols||(r<rows&&lens[r+1][c]>=lens[r][c+1]))r++;else c++}
   if(open)runs.push([...open,r,c]);
   for(const [from,to,until,end] of runs){
     const objects=marked(newer.slice(to,end));if(!objects.length){const anchor=newAll[Math.max(0,prefix+to-1)];if(anchor)objects.push(anchor.object)}
     changes.push({kind:from===until?"Inserted":to===end?"Deleted":"Changed",earlier:x,page:y,before:joined(old.slice(from,until)),after:joined(newer.slice(to,end)),objects});
   }
 }
 return {changes:changes.slice(0,100),omitted:Math.max(0,changes.length-100)};
}
const literal = pages=>"vec!["+pages.map(row=>"vec!["+row.map(w=>"Word{text:"+JSON.stringify(w.text)+".into(),object:"+JSON.stringify(w.object)+".into()}").join(",")+"]").join(",")+"]";
const capture=process.argv.includes("--capture");
let source=readFileSync(file,"utf8");
if (!capture) {
 const report=readFileSync(fileURLToPath(new URL("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🆚️compare/🦀️.rs",root)),"utf8");
 const clipped=report.slice(report.indexOf("fn clipped("),report.indexOf("/// 🏷️ The stable name"));
 const constructor=report.slice(report.indexOf("    pub fn new(output: ComparisonOutput)"),report.indexOf("    pub fn encode(&self)"));
 assert(clipped.startsWith("fn clipped(")&&constructor.startsWith("    pub fn new("));
 source+="\nstruct CompareReport { changes: Vec<Difference>, omitted: usize, active: Option<usize> }\n"+clipped+"\nimpl CompareReport {\n"+constructor+"}\n";
}
source+=String.raw`
fn clip_for_witness(s:&str)->String { match s.char_indices().nth(120) { Some((i,_))=>format!("{}…",&s[..i]),None=>s.to_string() } }
fn hex_for_witness(s:&str)->String {s.as_bytes().iter().map(|b|format!("{b:02x}")).collect()}
fn emit_for_witness(omitted:usize,changes:Vec<Difference>) {
 println!("B\t{omitted}");
 for c in changes.into_iter().take(100) {
  let old=clip_for_witness(&c.before); let new=clip_for_witness(&c.after);
  println!("R\t{:?}\t{}\t{}\t{}\t{}\t{}",c.kind,c.earlier_page.map_or("-".into(),|x|x.to_string()),c.page.map_or("-".into(),|x|x.to_string()),hex_for_witness(&old),hex_for_witness(&new),c.objects.iter().take(16).map(|x|hex_for_witness(x)).collect::<Vec<_>>().join(","));
 }
 println!("E");
}
fn main(){
`;
for(const c of cases) source+="{let mut c=Comparison::new("+literal(c.earlier)+","+literal(c.current)+");let output=loop {if let Some(value)=c.step(){break value;}};"+(capture?"let omitted=output.len().saturating_sub(100);emit_for_witness(omitted,output);":"let report=CompareReport::new(output);assert!(report.active.is_none());emit_for_witness(report.omitted,report.changes);")+"}\n";
source+="}\n";
const generated=join(ticket,"🗑️generated");mkdirSync(generated,{recursive:true});const temp=mkdtempSync(join(generated,"compare-retain-"));
try {
 const binary=join(temp,process.platform==="win32"?"compare.exe":"compare");
 const built=spawnSync("rustc",["--edition=2021","-o",binary,"-"],{input:source,encoding:"utf8"});assert.equal(built.status,0,built.stderr);
 const run=spawnSync(binary,[],{encoding:"utf8",maxBuffer:10_000_000});assert.equal(run.status,0,run.stderr);
 const lines=run.stdout.trim().split("\n"), results=[];let result;
 const unhex=x=>Buffer.from(x,"hex").toString("utf8"), num=x=>x==="-"?null:Number(x);
 for(const line of lines){const p=line.split("\t");if(p[0]==="B")result={omitted:Number(p[1]),changes:[]};else if(p[0]==="E")results.push(result);else if(p[0]==="R")result.changes.push({kind:p[1],earlier:num(p[2]),page:num(p[3]),before:unhex(p[4]),after:unhex(p[5]),objects:p[6]?p[6].split(",").map(unhex):[]});else throw Error("bad output "+line)}
 assert.equal(results.length,cases.length);
 cases.forEach((c,i)=>assert.deepEqual(results[i],ref(c.earlier,c.current),c.name));
 if(capture)writeFileSync(baseline,JSON.stringify({cases:cases.map(c=>c.name),results},null,2)+"\n");
 else assert.deepEqual(results,JSON.parse(readFileSync(baseline,"utf8")).results);
 console.log("Compare report: "+cases.length+" neutral cases match original Rust and independent JS, including Unicode, deletion anchors, object and 100-row limits.");
}finally{rmSync(temp,{recursive:true,force:true})}
