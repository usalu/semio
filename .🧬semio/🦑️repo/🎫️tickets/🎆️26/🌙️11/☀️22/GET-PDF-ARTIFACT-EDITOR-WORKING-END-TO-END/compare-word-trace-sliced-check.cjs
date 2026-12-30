const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, diff=f.readFileSync(p.join(process.argv[2],"🔭️view/🆚️compare/🧮️diff/🦀️.rs"),"utf8").split("#[cfg(test)]")[0];
const prototype=f.readFileSync(p.join(root,"compare-word-trace-sliced.rs"),"utf8");
const mounted=diff.includes("struct WordTrace"), scratch=process.argv.includes("--mounted-control");
if(mounted&&scratch)throw Error("the unsliced production control is historical");
const tests=[
"fn words(n:usize, seed:usize)->Vec<Word>{ (0..n).map(|i| Word { text:format!(\"{}-猫\",(i*i+seed*i+i/3+seed)%29),object:\"object\".into() }).collect() }",
"fn check(left:usize,right:usize,seed:usize,batch:usize) {",
"let old=words(left,seed); let new=words(right,seed+7); let original=word_directions(&old,&new).unwrap();",
"let (trace,transposed,turns)=trial(&old,&new,batch);",
"let expected=left.max(right).div_ceil(batch); assert_eq!(turns,expected,\"{left} x {right}, batch {batch}\");",
"assert_eq!(transposed,original.1); assert!(trace.iter().map(|item|*item as u8).eq(original.0.iter().map(|item|*item as u8)));",
"}",
...(scratch?[
"fn trial(old:&[Word],new:&[Word],_:usize)->(Vec<Direction>,bool,usize) { let (trace,t)=word_directions(old,new).unwrap(); (trace,t,1) }",
]:[
"fn trial(old:&[Word],new:&[Word],batch:usize)->(Vec<Direction>,bool,usize) { let mut state=WordTrace::new(old,new).unwrap();let mut turns=0;",
"assert!(!state.advance(old,new,0)); assert!(state.trace.is_empty());",
"loop {let before=state.trace.len();let done=state.advance(old,new,batch);turns+=1;let cells=state.trace.len()-before;",
"assert!(cells>0&&cells<=old.len().min(new.len())*batch); if done {break;}} let (trace,t)=state.finish(); (trace,t,turns) }",
"fn normal_slice() { let old=words(2000,11); let new=words(2000,13); let mut state=WordTrace::new(&old,&new).unwrap();",
"let mut turns=0;loop {let before=state.trace.len();let done=state.slice(&old,&new); turns+=1;assert!(state.trace.len()-before<=WORD_TRACE_CELLS_PER_SLICE);if done{break;}}",
"println!(\"{turns} continuations for four million cells\");let (trace,t)=state.finish();let original=word_directions(&old,&new).unwrap(); assert_eq!(t,original.1);assert!(trace.iter().map(|item|*item as u8).eq(original.0.iter().map(|item|*item as u8)));",
"let mut canceled=WordTrace::new(&old,&new).unwrap();assert!(!canceled.slice(&old,&new));drop(canceled);",
"assert!(WordTrace::new(&[],&new).is_none());assert!(WordTrace::new(&words(2001,3),&new).is_none());}",
]),
"fn main(){ for (l,r) in [(2,3),(6,2),(4,4),(18,24),(24,18),(43,17),(15,30)] {for seed in 0..17 {for batch in [1,2,3,7,usize::MAX]{check(l,r,seed,batch);}}}",
...(scratch?[]:["normal_slice();"]),
"println!(\"595 sliced traces matched uninterrupted directions\");}",
].join("\n");
const src=p.join(root,"🗑️generated","compare-word-trace-sliced-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");
const uninterrupted="fn word_directions(old:&[Word],new:&[Word])->Option<(Vec<Direction>,bool)>{let mut trace=WordTrace::new(old,new)?; assert!(trace.advance(old,new,usize::MAX)); Some(trace.finish())}";
f.writeFileSync(src,[diff,mounted?uninterrupted:scratch?"":prototype,tests].join("\n"));
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","-O","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
