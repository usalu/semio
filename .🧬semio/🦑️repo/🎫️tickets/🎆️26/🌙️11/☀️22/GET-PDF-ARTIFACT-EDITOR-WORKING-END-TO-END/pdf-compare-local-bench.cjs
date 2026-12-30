const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated");
const source=f.readFileSync(p.join(product,"🔭️view/🆚️compare/🧮️diff/🦀️.rs"),"utf8").split("#[cfg(test)]")[0];
const old=[
"fn previous(old:&[Word],new:&[Word])->Vec<Difference>{let width=new.len()+1;let mut lengths=vec![0u32;(old.len()+1)*width];",
"for row in (0..old.len()).rev(){for column in (0..new.len()).rev(){lengths[row*width+column]=if old[row].text==new[column].text{lengths[(row+1)*width+column+1]+1}else{lengths[(row+1)*width+column].max(lengths[row*width+column+1])};}}",
"let (mut row,mut column,mut open,mut changes,mut omitted)=(0,0,None,Vec::new(),0);",
"while row<old.len()||column<new.len(){if row<old.len()&&column<new.len()&&old[row].text==new[column].text{",
"if let Some((from,to))=open.take(){word_run(old,new,new,0,0,0,(from,row,to,column),&mut changes,&mut omitted);} (row,column)=(row+1,column+1);continue;}",
"open.get_or_insert((row,column));if column==new.len()||row<old.len()&&lengths[(row+1)*width+column]>=lengths[row*width+column+1]{row+=1;}else{column+=1;}}",
"if let Some((from,to))=open {word_run(old,new,new,0,0,0,(from,row,to,column),&mut changes,&mut omitted);}changes}"
].join("\n");
const runtime=[source,old,
"use std::{hint::black_box,time::Instant};",
"fn mounted(earlier:&[Word],current:&[Word])->Vec<Difference>{let mut changes=Vec::new();let mut omitted=0;let mut trace=WordComparison::new(earlier,current);while !trace.step(earlier,current,0,0,&mut changes,&mut omitted){}changes}",
"fn fixture(count:usize,group:u64,label:&str)->Vec<Word>{let mut s=group;let id=std::sync::Arc::<str>::from(label);(0..count).map(|i|{s=s.wrapping_mul(6364136223846793005).wrapping_add(1);Word{text:if i==0||i+1==count{label.into()}else{format!(\"w{}\",s>>58)},object:id.clone()}}).collect()}",
"fn one(f:fn(&[Word],&[Word])->Vec<Difference>,old:&[Word],new:&[Word])->u128{let t=Instant::now();black_box(f(black_box(old),black_box(new)));t.elapsed().as_micros()}",
"fn main(){ for (name,old,new) in [(\"balanced\",fixture(2000,11,\"old\"),fixture(2000,43,\"new\")), (\"wide\",fixture(1000,11,\"old\"),fixture(4000,43,\"new\")), (\"long\",fixture(4000,11,\"old\"),fixture(1000,43,\"new\"))] {",
"assert_eq!(previous(&old,&new),mounted(&old,&new));let mut before=Vec::new();let mut after=Vec::new();",
"for i in 0..9{if i%2==0{before.push(one(previous,&old,&new));after.push(one(mounted,&old,&new));}else{after.push(one(mounted,&old,&new));before.push(one(previous,&old,&new));}}",
"before.sort_unstable();after.sort_unstable();println!(\"{name} full-matrix median={}us mounted median={}us\",before[4],after[4]);}}",
].join("\n");
const src=p.join(gen,"pdf-compare-local-bench.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","-O","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
