import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {spawnSync} from "node:child_process";
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {resolve} from "node:path";
import {registeredToolExecutableV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import fixture from "./flow-surface-presentation.json" with {type:"json"};

test("Flow GPU presentation uses distinct revisions and reports delivery",()=>{
 const source=readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🖼️surface-presentation/🦀️.rs"),"utf8"),start=source.indexOf("    pub fn present_surface_scene(surface:"),end=source.indexOf("\n    }",start);
 expect(start).toBeGreaterThan(0);expect(end).toBeGreaterThan(start);
 expect(source).toContain("static SCENE_REVISION: Cell<u64> = const { Cell::new(0) };");
 const method=source.slice(start,end+6),generated=resolve(import.meta.dirname,"🗑️generated"),input=resolve(generated,"flow-surface-test.rs"),binary=resolve(generated,"flow-surface-test");mkdirSync(generated,{recursive:true});
 const rows=fixture.cases.map(row=>`(${row.dpr}.0,${["presented","deferred","error","absent"].indexOf(row.gpu)},${row.expected},${row.revision??0},${row.scaled??false})`).join(",");
 const code=`use std::{cell::{Cell,RefCell},collections::BTreeMap};
#[derive(Clone)] struct Scene{scaled:bool} type Color=();
mod canvas { pub mod render { pub fn scale_scene_for_device_pixel_ratio(mut s:super::super::Scene,_:f64)->super::super::Scene{s.scaled=true;s} } }
#[derive(Default)] struct CanvasGpuSession; impl CanvasGpuSession {fn gpu_ready(&self)->bool{true} fn render_frame(&mut self,r:u64,s:&Scene,_:Color)->Result<bool,()>{CALL.with(|c|c.set((r,s.scaled)));OUTCOME.with(|o|match o.get(){0=>Ok(true),1=>Ok(false),_=>Err(())})}}
thread_local!{static SURFACE_CANVASES:RefCell<BTreeMap<u32,CanvasGpuSession>>=const{RefCell::new(BTreeMap::new())};static SCENE_REVISION:Cell<u64>=const{Cell::new(0)};static OUTCOME:Cell<i32>=const{Cell::new(0)};static CALL:Cell<(u64,bool)>=const{Cell::new((0,false))};}
${method}
fn main(){SURFACE_CANVASES.with(|m|{m.borrow_mut().insert(1,CanvasGpuSession);});for (dpr,outcome,expected,revision,scaled) in [${rows}]{OUTCOME.with(|o|o.set(outcome));CALL.with(|c|c.set((0,false)));let surface=if outcome==3{2}else{1};assert_eq!(present_surface_scene(surface,&Scene{scaled:false},(),dpr),expected);assert_eq!(CALL.with(|c|c.get()),(revision,scaled));}}`;
 writeFileSync(input,code);const located=spawnSync(registeredToolExecutableV1("rustup"),["which","rustc"],{encoding:"utf8"});expect(located.status).toBe(0);const built=spawnSync(located.stdout.trim(),["--edition=2021",input,"-o",binary],{encoding:"utf8"});expect(built.status,built.stderr).toBe(0);const run=spawnSync(binary,{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const db=new Database(":memory:");try{const rows=db.query("select json_extract(value,'$.revision') revision from json_each(?1) where json_extract(value,'$.revision') is not null order by key").all(JSON.stringify(fixture.cases));expect(rows.map((row:any)=>row.revision)).toEqual([1,2,3,4]);}finally{db.close();}
 expect(source).toMatch(/pub fn present_surface_scene\(_surface: u32, _scene: &Scene, _clear: Color, _dpr: f64\) -> bool\s*\{\s*false\s*\}/u);
});
