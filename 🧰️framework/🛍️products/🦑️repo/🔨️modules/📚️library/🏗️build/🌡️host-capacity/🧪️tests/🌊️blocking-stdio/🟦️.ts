import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {Writable} from "node:stream";
import {setTimeout as sleep} from "node:timers/promises";
import {awaitBlockingStdioExitV1,spawnBlockingStdioV1} from "../../⌨️command/🌊️relay/🟦️.ts";
import {createCapacitySettleV1} from "../../⌨️command/🏁️settle/🟦️.ts";
import pump from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🧵️tee/🧪️tests/pump-vector.json";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"hb-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const megabytes=3,writer=`const fs=require("fs"),line=Buffer.alloc(1023,120);line[1022]=10;for(let i=0;i<${megabytes}*1024;i++)fs.writeSync(1,line);fs.writeSync(2,"done\\n")`;
const slowReader=(count:{bytes:number})=>new Writable({highWaterMark:1024,write(chunk,_,done){count.bytes+=chunk.length;setTimeout(done,count.bytes<=65536?1500:0);}});

/** 🌊️ A child that writes megabytes through a slow consumer ends with exit 0 and never meets `EAGAIN`, wherever the parent's own stream came from. */
test("the relay gives the child blocking pipes that a slow consumer drains without EAGAIN",async()=>{
 const count={bytes:0},err=new Writable({write(_c,_e,done){done();}}),child=spawnBlockingStdioV1("node",["-e",writer],{},{stdout:slowReader(count) as never,stderr:err as never});
 const code=await new Promise<number|null>(resolve=>child.once("close",resolve));
 expect(code).toBe(0);expect(count.bytes).toBe(megabytes*1024*1023);
});

test("repo capacity run keeps a child's output intact when its own stdout is a pipe that Bun marked non-blocking and a reader is slow",async()=>{
 const directory=fresh(),driver=join(import.meta.dir,"📜️driver.ts");
 const child=spawn(process.execPath,[driver,directory,"node","-e",writer],{stdio:["ignore","pipe","pipe"]});
 let bytes=0,diagnostics="";child.stderr.on("data",chunk=>{diagnostics+=chunk;});
 await sleep(1500);
 child.stdout.on("data",chunk=>{bytes+=chunk.length;});
 const code=await new Promise<number|null>(resolve=>child.once("close",resolve));
 expect(diagnostics).not.toMatch(/EAGAIN|temporarily unavailable/u);
 expect(diagnostics).toContain("done");
 expect(code).toBe(0);expect(bytes).toBe(megabytes*1024*1023);
},60000);

/** 🌊️ Shared vector `pump-vector.json` (the Rust pump runs the same): a child writing N bytes to each stream far above the pipe buffer through `repo capacity run` ends with exit 0 and the complete count on each stream. */
for(const row of pump.cases)test(`repo capacity run delivers every byte of both streams: ${row.name}`,async()=>{
 const directory=fresh(),script=`const fs=require("fs"),chunk=Buffer.alloc(65536,"${row.stdout}"),other=Buffer.alloc(65536,"${row.stderr}");for(let left=${row.bytes};left>0;left-=65536){fs.writeSync(1,chunk,0,Math.min(65536,left));fs.writeSync(2,other,0,Math.min(65536,left));}`;
 const child=spawn(process.execPath,[join(import.meta.dir,"📜️driver.ts"),directory,"node","-e",script],{stdio:["ignore","pipe","pipe"]});
 let out=0,err=0,diagnostics="";child.stdout.on("data",chunk=>{out+=chunk.length;});child.stderr.on("data",chunk=>{diagnostics+=chunk;err+=[...chunk].filter(byte=>byte===row.stderr.charCodeAt(0)).length;});
 const code=await new Promise<number|null>(resolve=>child.once("close",resolve));
 expect(diagnostics).not.toMatch(/EAGAIN|temporarily unavailable/u);
 expect(code).toBe(row.exit);expect(out).toBe(row.bytes);expect(err).toBe(row.bytes);
},60000);

/** 🏁 A direct child that exits while a background grandchild keeps the pipes open returns its status promptly, the grandchild is reported, and output written before the exit is kept. */
test("the relay returns the child's exit when an orphaned grandchild holds the pipes",async()=>{
 const chunks:string[]=[],diagnostics:string[]=[],sink=(into:string[])=>new Writable({write(chunk,_e,done){into.push(String(chunk));done();}}),out=sink(chunks),err=sink(diagnostics);
 const child=spawnBlockingStdioV1("sh",["-c","sleep 30 & echo done $!; exit 7"],{},{stdout:out as never,stderr:err as never});
 const started=Date.now(),{code}=await awaitBlockingStdioExitV1(child,{stdout:out as never,stderr:err as never},300);
 expect(code).toBe(7);expect(Date.now()-started).toBeLessThan(5000);
 expect(chunks.join("")).toContain("done");expect(diagnostics.join("")).toContain("background process");
 expect(child.stdout?.destroyed).toBe(true);
 process.kill(Number(/done (\d+)/u.exec(chunks.join(""))![1]));
});

test("the relay does not report an orphan when the pipes close with the child",async()=>{
 const diagnostics:string[]=[],out=new Writable({write(_c,_e,done){done();}}),err=new Writable({write(chunk,_e,done){diagnostics.push(String(chunk));done();}});
 const child=spawnBlockingStdioV1("sh",["-c","echo a; exit 3"],{},{stdout:out as never,stderr:err as never});
 expect((await awaitBlockingStdioExitV1(child,{stdout:out as never,stderr:err as never})).code).toBe(3);
 expect(diagnostics.join("")).toBe("");
});

/** 🧱️ An orphan that keeps the pipe open and keeps writing cannot renew the progress drain for ever: the ceiling after the exit ends the relay. */
test("the relay returns the child's exit when a chatty orphan keeps writing into the pipes",async()=>{
 const chunks:string[]=[],sink=new Writable({write(chunk,_e,done){chunks.push(String(chunk));done();}}),quiet=new Writable({write(_c,_e,done){done();}});
 const child=spawnBlockingStdioV1("sh",["-c","(while true; do echo tick; sleep 0.05; done) & echo pid $!; exit 4"],{},{stdout:sink as never,stderr:quiet as never});
 const started=Date.now(),{code}=await awaitBlockingStdioExitV1(child,{stdout:sink as never,stderr:quiet as never},300,1000);
 const elapsed=Date.now()-started;process.kill(Number(/pid (\d+)/u.exec(chunks.join(""))![1]));
 expect(code).toBe(4);expect(elapsed).toBeGreaterThanOrEqual(900);expect(elapsed).toBeLessThan(5000);
});

const runDriver=async(command:readonly string[],environment:Record<string,string>={})=>{
 const directory=fresh(),started=Date.now();
 const child=spawn(process.execPath,[join(import.meta.dir,"📜️driver.ts"),directory,...command],{stdio:["ignore","pipe","pipe"],env:{...process.env,...environment}});
 let stdout="",diagnostics="";child.stdout.on("data",chunk=>{stdout+=chunk;});child.stderr.on("data",chunk=>{diagnostics+=chunk;});
 const code=await new Promise<number|null>(resolve=>child.once("close",resolve));
 return{code,stdout,diagnostics,elapsed:Date.now()-started};
};

/** 🪆️ A nested `repo` child under `repo capacity run` ends the wrapper by itself: the driver has no `process.exit`, so a handle or a promise the run leaves behind would hang it until the timeout. */
test("repo capacity run exits by itself after a nested repo child finished",async()=>{
 const repo=process.env.SEMIO_TOOL_REPO??"repo",{code,stdout,diagnostics,elapsed}=await runDriver([repo,"--help"]);
 expect(diagnostics).not.toMatch(/still alive/u);
 expect(code).toBe(0);expect(stdout.length).toBeGreaterThan(0);expect(elapsed).toBeLessThan(40000);
},60000);

/** ⛳️ The terminal path: a wrapper that something leaves alive after its command ended leaves with the status of the command after the settle bound, and says so in both languages. */
test("repo capacity run leaves with the command's status when a leftover handle keeps it alive",async()=>{
 const {code,diagnostics,elapsed}=await runDriver(["sh","-c","exit 6"],{SEMIO_TEST_LEAK:"1",SEMIO_TEST_SETTLE_MILLISECONDS:"1500"});
 expect(code).toBe(6);expect(diagnostics).toContain("still alive 2 s after");expect(diagnostics).toContain("noch 2 s");
 expect(elapsed).toBeGreaterThanOrEqual(1500);expect(elapsed).toBeLessThan(30000);
},60000);

test("the settle path stays silent and the timer never keeps the process alive when the wrapper ends by itself",async()=>{
 const {code,diagnostics,elapsed}=await runDriver(["sh","-c","exit 0"],{SEMIO_TEST_SETTLE_MILLISECONDS:"30000"});
 expect(code).toBe(0);expect(diagnostics).not.toContain("still alive");expect(elapsed).toBeLessThan(20000);
},60000);

test("the settle path reports the latest status and leaves once",async()=>{
 const lines:string[]=[],exits:number[]=[],settle=createCapacitySettleV1({milliseconds:20,write:line=>lines.push(line),exit:status=>{exits.push(status);}});
 settle.exited(5);settle.returned(7);settle.returned(8);
 await sleep(200);
 expect(exits).toEqual([8]);expect(lines).toHaveLength(1);expect(lines[0]).toContain("the run returned");expect(lines[0]).toContain("status 8");
});
