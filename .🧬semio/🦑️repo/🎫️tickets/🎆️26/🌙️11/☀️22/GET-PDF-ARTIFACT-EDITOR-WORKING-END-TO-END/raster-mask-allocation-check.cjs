const a=require('node:assert/strict'),f=require('node:fs'),p=require('node:path');
const {spawnSync}=require('node:child_process');
const raster=f.readFileSync(p.join(process.argv[2],'🖼️page-picture','🦀️.rs'),'utf8');
const alloc=raster.match(/^    fn coverage\([\s\S]+?^    \}/m)?.[0];
a(alloc);
const bounded=alloc.includes('Result<Mask, PageRasterError>');
const stable=alloc.replace('fn coverage(', 'fn stable_coverage(').replace('found.sort_unstable_by','found.sort_by');
const mask=raster.slice(raster.indexOf('struct Mask {'),raster.indexOf('fn mask_intersects'));
const picture=raster.slice(raster.indexOf('struct Picture {'),raster.indexOf('impl Picture {'));
const helper=raster.match(/^fn rect_coverage[\s\S]+?^\}/m)?.[0]??'';
const subrows=raster.match(/^const SUBROWS: usize = \d+;/m)?.[0];
a(subrows);
const code=[`
#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
struct Injection;
static FAIL:AtomicUsize=AtomicUsize::new(0);
fn refused()->bool {
    let count=FAIL.load(SeqCst);
    count!=0 && FAIL.fetch_sub(1,SeqCst)==1
}
unsafe impl GlobalAlloc for Injection {
    unsafe fn alloc(&self,layout:Layout)->*mut u8 {if refused(){std::ptr::null_mut()}else{unsafe{System.alloc(layout)}}}
    unsafe fn realloc(&self,pointer:*mut u8,layout:Layout,size:usize)->*mut u8 {
        if refused(){std::ptr::null_mut()}else{unsafe{System.realloc(pointer,layout,size)}}
    }
    unsafe fn dealloc(&self,pointer:*mut u8,layout:Layout){unsafe{System.dealloc(pointer,layout)}}
}
#[global_allocator]static INJECTION:Injection=Injection;
type Point=(f64,f64);
type Contour=Vec<Point>;
`,subrows,mask,picture,helper,'impl Picture {',alloc,stable,'}',`
fn main() {
    let canvas=Picture{width:3,height:3,pixels:vec![[1.;3];9]};
    let square=vec![(0.,0.),(2.,0.),(2.,2.),(0.,2.)];
    let path=[square.clone(),square];
    let actual=canvas.coverage(&path,false)${bounded?'.unwrap()':''};
    assert_eq!(actual.values,vec![1.;4]);
    for allocation in [1,2,3] {
        FAIL.store(allocation,SeqCst);
        let refused=canvas.coverage(&path,false);
        FAIL.store(0,SeqCst);
        ${bounded?'assert!(matches!(refused,Err(PageRasterError::Capacity)));':'drop(refused);'}
    }
    let retry=canvas.coverage(&path,false)${bounded?'.unwrap()':''};
    assert_eq!(retry.values,vec![1.;4]);
    ${bounded?`
    let mut contours=Vec::new();
    for index in 0..96 {
        let inset=(index%4) as f64*0.25;
        let mut rectangle=vec![(0.,inset),(2.,inset),(2.,3.-inset),(0.,3.-inset)];
        if index%3==0 {rectangle.reverse();}
        contours.push(rectangle);
    }
    for even_odd in [false,true] {
        assert_eq!(canvas.coverage(&contours,even_odd).unwrap().values,canvas.stable_coverage(&contours,even_odd).unwrap().values);
    }
    let huge=Picture{width:usize::MAX,height:usize::MAX,pixels:Vec::new()};
    let giant=[vec![(0.,0.),(usize::MAX as f64,usize::MAX as f64)]];
    assert!(matches!(huge.coverage(&giant,false),Err(PageRasterError::Capacity)));
    `:''}
}`].join('\n');
const generated=p.join(__dirname,'🗑️generated'), src=p.join(generated,'raster-mask-allocation.rs');
const out=p.join(generated,process.platform==='win32'?'raster-mask-allocation.exe':'raster-mask-allocation');
f.writeFileSync(src,code);
a.equal(spawnSync('rustup',['run','nightly-2026-07-20','rustc','--edition=2021',src,'-o',out],{stdio:'inherit'}).status,0);
const run=spawnSync(out,[],{encoding:'utf8'});
if(run.status!==0) console.error(run.stderr);
a.equal(run.status,0,run.signal??'raster mask case');
console.log('exact coverage returned typed refusal at three allocator sites and rendered the retry');
