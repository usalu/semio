/** 🧯️ Contract: a compiler whose process tree makes no CPU progress for the policy window is killed and fails the compilation (never hangs, never silently retries) with a bilingual message naming the process states; a compiler that computes, or whose tree the host warden stopped, is left alone.
 * @see ../../🧯️stall/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {wrapRustcV1} from "../../📜️script.ts";
import {StallWatchV1,cpuSecondsOfV1,parseProcessTableV1,processAncestorsV1,processStatesV1,processTreeV1,stallLimitsV1,type ProcessRowV1} from "../../🧯️stall/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fixture=(source:string):string=>{const root=mkdtempSync(join(tmpdir(),"unit-stall-"));roots.push(root);const file=join(root,"compiler.ts");writeFileSync(file,source);return file;};
const row=(pid:number,ppid:number,state:string,cpuSeconds:number):ProcessRowV1=>({pid,ppid,state,cpuSeconds});
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch{return false;}};
const python=(()=>{for(const name of ["python3","python"])if(spawnSync(name,["--version"]).status===0)return name;return undefined;})();
const wrap=async(file:string,milliseconds:string)=>{
 const lines:string[]=[],write=process.stderr.write.bind(process.stderr);
 process.stderr.write=((chunk:string|Uint8Array)=>{lines.push(String(chunk));return true;}) as typeof process.stderr.write;
 try{const status=await wrapRustcV1(["--crate-name","fake_unit","--out-dir","o","-Z","threads=0"],{SEMIO_UNIT_CACHE_INNER:JSON.stringify([process.execPath,file]),SEMIO_UNIT_CACHE_STALL_MILLISECONDS:milliseconds},process.cwd());return{status,lines:lines.join("")};}
 finally{process.stderr.write=write;}
};

test("the policy window and the operator override give the limits; zero turns the watchdog off",()=>{
 expect(schema.definitions.Policy.const.stall.idleMilliseconds).toBe(300000);
 expect(stallLimitsV1({})?.idleMilliseconds).toBe(300000);
 expect(stallLimitsV1({SEMIO_UNIT_CACHE_STALL_MILLISECONDS:"1000"})).toMatchObject({idleMilliseconds:1000,pollMilliseconds:200});
 expect(stallLimitsV1({SEMIO_UNIT_CACHE_STALL_MILLISECONDS:"0"})).toBeUndefined();
});

test("the process table, its tree and its ancestors are read as ps and the Windows query print them",()=>{
 const rows=parseProcessTableV1("  1     0 Ss   0:01.50\n 10     1 T    1-02:03:04\n 20    10 S    00:00:09\n 30    20 S+   0:00.00\njunk\n","darwin");
 expect(rows.map(r=>[r.pid,r.state,r.cpuSeconds])).toEqual([[1,"Ss",1.5],[10,"T",93784],[20,"S",9],[30,"S+",0]]);
 expect(processTreeV1(rows,20).map(r=>r.pid)).toEqual([20,30]);
 expect(processAncestorsV1(rows,20).map(r=>r.pid)).toEqual([10,1]);
 expect(processStatesV1(processAncestorsV1(rows,20))).toBe("10:T,1:Ss");
 expect(parseProcessTableV1("5 1 12.5\n","win32")).toEqual([row(5,1,"-",12.5)]);
 expect(cpuSecondsOfV1("bad")).toBeUndefined();
});

test.skipIf(python===undefined)("the CPU time text of every shape equals the independent Python reading",()=>{
 const texts=["0:01.50","00:00:09","1-02:03:04","12:34","7"],script="import sys\nfor t in sys.argv[1:]:\n d,_,r=t.partition('-') if '-' in t else ('0','',t)\n p=[float(x) for x in r.split(':')]\n while len(p)<3:p.insert(0,0.0)\n print(int(d)*86400+p[0]*3600+p[1]*60+p[2])";
 const run=spawnSync(python!,["-c",script,...texts],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(texts.map(cpuSecondsOfV1)).toEqual(run.stdout.trim().split("\n").map(Number));
});

test("the watch stalls only after the window without CPU growth; growth, a changed tree or a stopped process restart it",()=>{
 const watch=new StallWatchV1({idleMilliseconds:1000,pollMilliseconds:100,progressMilliseconds:50},0),tree=[row(1,0,"S",1)];
 expect(watch.observe(tree,0)).toBe("progress");
 expect(watch.observe(tree,900)).toBe("idle");
 expect(watch.observe([row(1,0,"S",1.2)],950)).toBe("progress");
 expect(watch.observe([row(1,0,"S",1.2)],1900)).toBe("idle");
 expect(watch.observe([row(1,0,"S",1.2),row(2,1,"S",0)],1950)).toBe("progress");
 expect(watch.observe([row(1,0,"S",1.2),row(2,1,"S",0)],2950)).toBe("stalled");
 const stopped=new StallWatchV1({idleMilliseconds:1000,pollMilliseconds:100,progressMilliseconds:50},0);
 for(const now of[0,1500,3000])expect(stopped.observe([row(1,0,"T",1)],now)).toBe("progress");
});

test.skipIf(process.platform==="win32")("a compiler that blocks at zero CPU is killed, fails with the policy status and a bilingual message, and is not retried",async()=>{
 const marker=join(tmpdir(),"unit-stall-pid-"+process.pid);
 const file=fixture(`import {appendFileSync} from "node:fs";appendFileSync(${JSON.stringify(marker)},process.pid+"\\n");setInterval(()=>{},1<<30);`);
 const began=Date.now(),{status,lines}=await wrap(file,"600");
 const pids=(await Bun.file(marker).text()).trim().split("\n").map(Number);rmSync(marker,{force:true});
 expect(status).toBe(schema.definitions.Policy.const.stall.exitStatus);
 expect(Date.now()-began).toBeLessThan(15000);
 expect(pids).toHaveLength(1);
 expect(alive(pids[0]!)).toBe(false);
 expect(lines).toContain("[unit-cache] stalled: the compiler of fake_unit (pid "+pids[0]+")");
 expect(lines).toContain(" / [unit-cache] Stillstand: Der Compiler von fake_unit (pid "+pids[0]+")");
 expect(lines).toMatch(new RegExp(`tree ${pids[0]}:\\S+, of its ancestors \\d+:`,"u"));
});

test.skipIf(process.platform==="win32")("a compiler that computes for longer than the window is not stalled",async()=>{
 const file=fixture(`const end=Date.now()+4000;while(Date.now()<end);`);
 const{status,lines}=await wrap(file,"2500");
 expect(status).toBe(0);
 expect(lines).not.toContain("stalled");
});
