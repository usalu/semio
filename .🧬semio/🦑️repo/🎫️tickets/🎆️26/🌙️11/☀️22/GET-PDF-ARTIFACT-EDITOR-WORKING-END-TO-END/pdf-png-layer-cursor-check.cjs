const fs=require("node:fs");
const path=require("node:path");
const assert=require("node:assert/strict");
const {spawnSync}=require("node:child_process");
const {DatabaseSync}=require("node:sqlite");
const [page]=process.argv.slice(2);
const source=fs.readFileSync(path.join(page,"📤️export/🦀️.rs"),"utf8");
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,"pdf-png-layer-cursor-fixtures.json"),"utf8"));
const db=new DatabaseSync(":memory:");
const order=db.prepare("SELECT v.value FROM json_each(?) g JOIN json_each(g.value) v ORDER BY g.key,v.key");
for (const row of fixture) {
  assert.deepEqual(order.all(JSON.stringify(row.groups)).map(x=>x.value),row.drawn,row.name);
  assert.equal(Math.max(1,Math.ceil((row.groups.length+row.drawn.length)/row.budget)),row.turns,row.name);
}
const draft=source.match(/^struct PageDraft \{[\s\S]+?\n\}/m)?.[0];
const draw=source.match(/^impl PageDraft \{[\s\S]+?\n\}/m)?.[0];
assert.ok(draw,"PNG export retains and advances the prepared paint cursor");
assert.ok(source.includes("Arc::clone(&painted.objects)"));
const code=[
'use std::sync::Arc;',
'struct PaintedObject { layers: Vec<u8> }',
'struct PageRaster { drawn: Vec<u8> }',
'#[derive(Debug)] enum PageRasterError { Capacity, ImageUnsupported }',
'impl PageRaster { fn draw_export(&mut self,layer:&u8)->Result<usize,PageRasterError> { self.drawn.push(*layer); Ok(1) } }',
draft, draw,
'fn verify(groups: &[&[u8]], budget:usize, expected:&[u8], turns:usize) {',
'    fn send<T:Send>(){} send::<PageDraft>();',
'    let cached=Arc::new(groups.iter().map(|layers|PaintedObject{layers:layers.to_vec()}).collect());',
'    let mut draft=PageDraft{raster:PageRaster{drawn:vec![]},objects:Arc::clone(&cached),object:0,layer:0};',
'    assert!(Arc::ptr_eq(&cached,&draft.objects));',
'    let original=Arc::downgrade(&cached); drop(cached);',
'    assert!(original.upgrade().is_some());',
'    let count=(1..=turns+1).find(|_| draft.draw(budget).unwrap()).unwrap();',
'    assert_eq!(count,turns); assert_eq!(draft.raster.drawn,expected);',
'    drop(draft); assert!(original.upgrade().is_none());',
'}',
'fn main(){',
...fixture.map(row=>'verify(&['+row.groups.map(group=>'&['+group+']').join(",")+'],'+row.budget+",&["+row.drawn+"],"+row.turns+");"),
'}'
].join("\n");
const output=path.join(__dirname,"🗑️generated");
const sourcePath=path.join(output,"pdf-png-layer-cursor-check.rs");
const binary=path.join(output,process.platform==="win32"?"pdf-png-layer-cursor-check.exe":"pdf-png-layer-cursor-check");
fs.writeFileSync(sourcePath,code);
const run=(exe,args)=>spawnSync(exe,args,{stdio:"inherit"}).status;
assert.equal(run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",sourcePath,"-o",binary]),0);
assert.equal(run(binary,[]),0);
console.log("Prepared layer cursor matched ordering, budget and shared custody in",fixture.length,"cases.");
