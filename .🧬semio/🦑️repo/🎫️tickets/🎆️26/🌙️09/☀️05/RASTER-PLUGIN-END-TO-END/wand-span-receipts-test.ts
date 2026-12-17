import {readFileSync} from "node:fs";
import {join} from "node:path";
import assert from "node:assert/strict";
import sharp from "sharp";
import {after} from "./stage-wand-span-receipts";
const cases=JSON.parse(readFileSync(join(import.meta.dir,"wand-span-receipts.fixture.json"),"utf8")).cases;
for(const c of cases){const expected:number[][]=[];for(let i=0;i<c.coverage.length;){const alpha=c.coverage[i],start=i;while(i<c.coverage.length&&c.coverage[i]===alpha)i++;if(alpha)expected.push([start,i-start,alpha]);}assert.deepEqual(expected,c.expectedSpans,c.id);const rgb=await sharp(Buffer.from(c.coverage),{raw:{width:c.coverage.length,height:1,channels:1}}).png().raw().toBuffer();assert.deepEqual([...rgb],c.coverage.flatMap((v:number)=>[v,v,v]));}
const table=cases.map((c:any)=>"check(\""+c.id+"\",&["+c.coverage.join(",")+"],"+c.fuel+","+c.copy+",&["+c.expectedSpans.map((s:number[])=>"("+s.join(",")+")").join(",")+"]);").join("\n");
const pre=String.raw`use std::mem::size_of;
#[derive(Clone,Copy,Debug)] struct RasterSelectionSpan{start:u32,length:u32,coverage:u32}
#[derive(Default)] struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
struct Grant{maximum_copy_bytes:usize}
struct Effect{fuel:usize,performed:usize}
impl Effect{fn remaining_work_units(&self)->Result<u64,()>{Ok(self.fuel as u64)} fn performed(&mut self,n:u64)->Result<bool,()>{if self.performed+n as usize>self.fuel{return Ok(false)}self.performed+=n as usize;Ok(true)}}
struct Writer{cursor:usize,total_pixels:usize,pending:Option<RasterSelectionSpan>,complete_span:bool}
impl Writer{fn run(&mut self,coverage:&[u8],effect:&mut Effect,grant:Grant,continue_work:&mut dyn FnMut()->bool)->Result<(bool,RetainedCloneProgress),()>{`;
const post=String.raw`}}
fn check(name:&str,coverage:&[u8],fuel:usize,copy:usize,expected:&[(u32,u32,u32)]){
let mut w=Writer{cursor:0,total_pixels:coverage.len(),pending:None,complete_span:false};let mut spans=Vec::new();let mut turns=0;
let mut denied=Effect{fuel,performed:0};let before=w.cursor;let (_,p)=w.run(coverage,&mut denied,Grant{maximum_copy_bytes:0},&mut||true).unwrap();assert_eq!((w.cursor,denied.performed,p.copied_bytes),(before,0,0));
let first_bytes=if coverage.first().copied().unwrap_or(0)==0{size_of::<usize>()}else{size_of::<Option<RasterSelectionSpan>>()+size_of::<usize>()};let mut short=Effect{fuel,performed:0};let (_,p)=w.run(coverage,&mut short,Grant{maximum_copy_bytes:first_bytes-1},&mut||true).unwrap();assert_eq!((w.cursor,short.performed,p.copied_bytes),(before,0,0));
let mut cancelled=Effect{fuel,performed:0};let (_,p)=w.run(coverage,&mut cancelled,Grant{maximum_copy_bytes:copy},&mut||false).unwrap();assert_eq!((w.cursor,cancelled.performed,p.copied_bytes),(before,0,0));
while w.cursor<coverage.len(){let mut e=Effect{fuel,performed:0};let (_,p)=w.run(coverage,&mut e,Grant{maximum_copy_bytes:copy},&mut||true).unwrap();assert!(e.performed<=fuel&&p.copied_bytes<=copy);assert_eq!(p.copied_items,usize::from(e.performed!=0));turns+=1;assert!(turns<10000);if w.complete_span{let span=w.pending.take().unwrap();spans.push((span.start,span.length,span.coverage));w.complete_span=false;}}
if let Some(span)=w.pending.take(){spans.push((span.start,span.length,span.coverage));}assert_eq!(spans,expected);println!("{} turns={} cursor={}",name,turns,w.cursor);}
fn main(){`;
const rust=pre+after+post+table+"}\n";
const binary=join(import.meta.dir,"🗑️generated/wand-span-loop-test");const compiler="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";const build=Bun.spawnSync([compiler,"--edition=2021","-o",binary,"-"],{stdin:Buffer.from(rust),stdout:"ignore",stderr:"pipe"});if(build.exitCode!==0)throw Error(build.stderr.toString());const run=Bun.spawnSync([binary],{stdout:"pipe",stderr:"pipe"});if(run.exitCode!==0)throw Error(run.stderr.toString());console.log(run.stdout.toString());console.log("Extracted candidate loop passed fixture, denied grant, cancellation and Sharp reference checks");
