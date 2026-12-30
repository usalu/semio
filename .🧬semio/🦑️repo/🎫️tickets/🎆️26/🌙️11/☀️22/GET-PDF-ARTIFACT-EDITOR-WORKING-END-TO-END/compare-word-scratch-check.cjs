const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, candidate=process.argv.includes("--sliced-candidate");
const diff=f.readFileSync(candidate?p.join(root,"🗑️generated","compare-sliced-module.rs"):p.join(process.argv[2],"🔭️view/🆚️compare/🧮️diff/🦀️.rs"),"utf8").split("#[cfg(test)]")[0];
const sliced=diff.includes("struct WordComparison");
const reference=f.readFileSync(p.join(root,"compare-word-alignment-check.cjs"),"utf8").split("const quoted =")[0];
const prelude=new Function("require","__dirname",reference+"\nreturn {checks,matrixReference,diffArrays};")(require,root);
function expected(earlier,current){
 let prefix=0,suffix=0;while(prefix<earlier.length&&prefix<current.length&&earlier[prefix]===current[prefix])prefix++;
 while(suffix<earlier.length-prefix&&suffix<current.length-prefix&&earlier.at(-suffix-1)===current.at(-suffix-1))suffix++;
 const old=earlier.slice(prefix,earlier.length-suffix),fresh=current.slice(prefix,current.length-suffix),trace=prelude.matrixReference(old,fresh);
 const runs=[];let i=0,j=0,from=-1,to=-1;
 for(const op of trace+"P"){
   if(op==="P"){
     if(from>=0){runs.push([old.slice(from,i).join(" "),fresh.slice(to,j).join(" ")]);from=-1;}
     i++;j++;
   }else{
     if(from<0){from=i;to=j;}
     if(op==="R")i++;else j++;
   }
 }
 return runs;
}
const longer=[[16,16],[16,28],[29,17],[15,22],[22,15],[33,19],[38,16]].map(([older,newer],i)=>{const alphabet=["a","b","猫","é","e\u0301","Δ"];const words=(count,side)=>[side,...Array.from({length:count-2},(_,j)=>alphabet[(j*j+j*(side==="old"?i+1:2*i+1)+i)%alphabet.length]),side];return {earlier:words(older,"old"),current:words(newer,"new")};});
for(const {earlier,current} of longer){const trace=prelude.matrixReference(earlier,current);const edits=prelude.diffArrays(earlier,current).reduce((n,row)=>n+(row.added||row.removed?row.count:0),0);a.equal(earlier.length+current.length-2*Array.from(trace).filter(op=>op==="P").length,edits);}
const checks=prelude.checks.concat(longer),quoted=words=>"&["+words.map(JSON.stringify).join(",")+"]";
const runtime=[diff,
"static LIMIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);",
"static PEAK: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);",
"use std::alloc::{GlobalAlloc, Layout, System}; use std::sync::atomic::Ordering::Relaxed;",
"struct Witness; #[global_allocator] static ALLOCATOR: Witness=Witness;",
"unsafe impl GlobalAlloc for Witness { unsafe fn alloc(&self,l:Layout)->*mut u8 {",
"  PEAK.fetch_max(l.size(),Relaxed); if l.size()==LIMIT.load(Relaxed){std::ptr::null_mut()}else{unsafe{System.alloc(l)}}",
"} unsafe fn dealloc(&self,p:*mut u8,l:Layout){unsafe{System.dealloc(p,l)}} }",
"fn words(source:&[&str])->Vec<Word>{source.iter().map(|text|Word{text:(*text).to_owned(),object:\"shared\".into()}).collect()}",
"fn compare(earlier:&[Word], current:&[Word])->Vec<Difference>{let mut changes=Vec::new();let mut omitted=0;"+(sliced?"let mut job=WordComparison::new(earlier,current);while !job.step(earlier,current,2,4,&mut changes,&mut omitted){}":"compare_words(earlier,current,2,4,&mut changes,&mut omitted);")+"assert_eq!(omitted,0);changes}",
"fn verify(earlier:&[&str], current:&[&str], expected:&[(&str,&str)]){let changes=compare(&words(earlier),&words(current));let actual:Vec<_>=changes.iter().map(|c|{assert_eq!((c.earlier_page,c.page),(Some(2),Some(4)));assert_eq!(c.objects.is_empty(),current.is_empty());(c.before.as_str(),c.after.as_str())}).collect();assert_eq!(actual,expected);}",
"fn main(){",
...Array.from({length:Math.ceil(checks.length/128)},(_,i)=>"group_"+i+"();"),
"let mut earlier=vec![\"a\";2000];let mut current=vec![\"b\";2000];earlier[999]=\"shared\";current[999]=\"shared\";",
"let (earlier,current)=(words(&earlier),words(&current));PEAK.store(0,Relaxed);",
"assert_eq!(compare(&earlier,&current).len(),2);let bytes=PEAK.load(Relaxed);assert!(bytes<=4_000_000,\"single allocation: {}\",bytes);",
"LIMIT.store(4_000_000,Relaxed);let fallback=compare(&earlier,&current);LIMIT.store(0,Relaxed);assert_eq!(fallback.len(),1);",
"LIMIT.store(8000,Relaxed);let fallback=compare(&earlier,&current);LIMIT.store(0,Relaxed);assert_eq!(fallback.len(),2);",
"println!(\"maximum scratch allocation: {bytes} bytes\");",
...(sliced?["multiple_turns();"]:[]),"}",
...(sliced?[
"fn multiple_turns(){let a=words(&(0..2000).map(|i|if i%2==0{\"old\"}else{\"shared\"}).collect::<Vec<_>>());let b=words(&(0..2000).map(|i|if i%2==0{\"new\"}else{\"shared\"}).collect::<Vec<_>>());let mut comparison=Comparison::new(vec![a],vec![b]);",
"assert!(comparison.step().is_none());assert!(comparison.step().is_none());assert_eq!(comparison.stage(),\"compare-words\");let mut calls=0;",
"let output=loop{calls+=1;assert!(calls<=70);if let Some(output)=comparison.step(){break output;}if comparison.progress().0==1{assert!(comparison.changes.is_empty());}};",
"assert!(calls>=60);assert_eq!((output.changes.len(),output.omitted),(100,900));assert!(output.changes.iter().all(|change|change.kind==DifferenceKind::Changed&&change.before==\"old\"&&change.after==\"new\"));println!(\"scheduler advances: {calls}\");}",
]:[]),
...Array.from({length:Math.ceil(checks.length/128)},(_,i)=>"fn group_"+i+"(){\n"+checks.slice(i*128,(i+1)*128).map(({earlier,current})=>"verify("+quoted(earlier)+","+quoted(current)+",&["+expected(earlier,current).map(([l,r])=>"("+JSON.stringify(l)+","+JSON.stringify(r)+")").join(",")+"]);").join("\n")+"\n}"),
].join("\n");
const src=p.join(root,"🗑️generated",(candidate?"compare-word-sliced-candidate-check.rs":"compare-word-scratch-check.rs")),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(checks.length,"full reports matched the independent matrix and jsdiff reference");
