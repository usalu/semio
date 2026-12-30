const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated");
const source=f.readFileSync(p.join(product,"🧮️png-filters-and-samples/🦀️.rs"),"utf8");
const native=["paeth","filter_row","choose_filter","accumulate_scores"].map(name=>source.match(new RegExp("^(?:pub\\(super\\) )?fn "+name+"\\([\\s\\S]+?\\n\\}","m"))[0]).join("\n");
const benchmark=[
native.replaceAll("pub(super) fn","fn"),"mod prototype { use super::{paeth,filter_row};",f.readFileSync(p.join(root,"png-fused-filter-prototype.rs"),"utf8").replace("fn fused_filter","pub(super) fn fused_filter"),"}",
"use std::{hint::black_box,time::Instant};",
"fn check(data:&[u8],width:usize,mounted:bool,output:&mut [u8]) -> usize {let mut sum=0;let mut prev=None;for row in data.chunks_exact(width){let filter=if mounted{choose_filter(row,prev,4,output)}else{prototype::fused_filter(row,prev,4,output)};sum+=usize::from(filter);black_box(&*output);prev=Some(row);}sum}",
"fn fixture(width:usize, height:usize, mode:usize)->Vec<u8>{let mut state=123u32; (0..width*height).map(|i|{ state=state.wrapping_mul(1664525).wrapping_add(1013904223);let (x,y)=(i%width,i/width);match mode{0=>(state>>24) as u8,1=>if (y%36)<4&&(x%91)<50 {0}else{255},_=>(x*7+y*13) as u8}}).collect()}",
"fn test(width:usize,height:usize,mode:usize){let data=fixture(width,height,mode);let (mut output,mut trial)=(vec![0;width],vec![0;width]);let mut prev=None;",
"for row in data.chunks_exact(width){let original=choose_filter(row,prev,4,&mut output);assert_eq!(prototype::fused_filter(row,prev,4,&mut trial),original);assert_eq!(output,trial);let mut scores=[0;5];for start in (0..row.len()).step_by(113){accumulate_scores(row,prev,4,start..(start+113).min(row.len()),&mut scores);}assert_eq!((0..5).min_by_key(|i|scores[*i]),Some(original as usize));prev=Some(row);}",
"let (mut first,mut second)=(Vec::new(),Vec::new());for i in 0..9{for old in if i%2==0{[true,false]}else{[false,true]}{let start=Instant::now();black_box(check(&data,width,old,&mut output));let time=start.elapsed().as_micros();if old{first.push(time);}else{second.push(time);}}}first.sort();second.sort();println!(\"{mode} {width}x{height} scanline bytes: mounted={}us prototype={}us\",first[4],second[4]);}",
"fn main(){ for a in [(4,9,0),(68,101,2),(2048,512,0),(2048,512,1),(2048,512,2)]{test(a.0,a.1,a.2);}}",
].join("\n");
const src=p.join(gen,"png-fused-filter-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,benchmark);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","-O","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
