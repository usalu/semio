import assert from "node:assert/strict";
import {join} from "node:path";
const [owner,out]=process.argv.slice(2);
const source=await Bun.file(owner).text();
const live=source.match(/if !progress\.done\{if before == \(cx\.fuel_remaining\(\), cx\.retained_progress\(\)\) \{cx\.note_silent_gate\(progress\.phase, None\);return Ok\(false\);\}continue;\}/u)?.[0];
assert(live);
const old='if !progress.done{if before == (cx.fuel_remaining(), cx.retained_progress()) {cx.note_silent_gate(progress.phase, None);}return Ok(false);}';
const program=(branch)=>[
'struct Progress { done: bool, phase: u8 }',
'struct Context { fuel: u16, grants: u16, calls: u16, stalls: u16, clock: u16, deadline: u16 }',
'impl Context {',
' fn fuel_remaining(&self)->u16{self.fuel}',
' fn retained_progress(&self)->u16{self.grants}',
' fn note_silent_gate(&mut self,_:u8,_:Option<()>){self.stalls+=1;}',
' fn should_yield(&self)->bool{self.fuel<3 || self.clock>=self.deadline}',
' fn step(&mut self,limit:u16, stall:bool, done:u16)->Progress{',
'  self.calls+=1;self.clock+=1;',
'  if !(stall && self.calls==limit){self.fuel-=3;self.grants+=1;}',
'  Progress{done:self.calls==done,phase:0}',
' }',
'}',
'fn run(cx:&mut Context, limit:u16, stall:bool, done:u16)->Result<bool,()> {',
' while !cx.should_yield(){',
'  let before=(cx.fuel_remaining(),cx.retained_progress());',
'  let progress=cx.step(limit,stall,done);',
branch,
'  return Ok(true);',
' }',
' Ok(false)',
'}',
'fn main(){ for (limit,stall,done,deadline) in [(0,false,600,512),(5,true,600,512),(0,false,15,512),(0,false,600,9)] {',
' let mut cx=Context{fuel:512,grants:0,calls:0,stalls:0,clock:0,deadline};',
' let ready=run(&mut cx,limit,stall,done).unwrap();',
' println!("{},{},{},{},{}",cx.calls,cx.grants,cx.fuel,cx.stalls,u8::from(ready));',
'} }',
].join("\n");
const rustc=".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc";
const output=[];
for(const [id,branch] of [["before",old],["after",live]]){
 const path=join(out,"vector-batch-"+id+".rs"),exe=join(out,"vector-batch-"+id);
 await Bun.write(path,program(branch));
 const compile=Bun.spawnSync([rustc,"--edition","2024","--crate-name","draw_vector_batch","-o",exe,path],{stderr:"inherit"});
 assert.equal(compile.exitCode,0);
 const run=Bun.spawnSync([exe],{stderr:"inherit"});assert.equal(run.exitCode,0);
 const rows=run.stdout.toString().trim().split("\n").map(row=>row.split(",").map(Number));
 console.log(id,JSON.stringify(rows));output.push(rows);
}
assert.deepEqual(output[0],Array.from({length:4},()=>[1,1,509,0,0]));
assert.deepEqual(output[1],[[170,170,2,0,0],[5,4,500,1,0],[15,15,467,0,1],[9,9,485,0,0]]);
await Bun.write(join(out,"vector-batch-kernel-result.json"),JSON.stringify(output));
