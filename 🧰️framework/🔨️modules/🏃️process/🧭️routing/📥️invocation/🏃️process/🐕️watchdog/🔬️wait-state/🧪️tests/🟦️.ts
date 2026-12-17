import{expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import Ajv from"ajv";
import schema from"../../🧬️schema/🔣️.json";
import{psClockSecondsV1,scriptProcessStarvedNoticeV1,scriptProcessStarvedV1,scriptProcessWaitStateV1,scriptProcessWaitStateRecordV1,type ScriptProcessWaitStatePortsV1}from"../🟦️.ts";
const validate=new Ajv({strict:true}).compile({...schema.definitions.WaitState,definitions:{}});
const files=(table:Record<string,string>):ScriptProcessWaitStatePortsV1["read"]=>path=>table[path];
const none:ScriptProcessWaitStatePortsV1["run"]=async()=>undefined;
test("a Linux child is named by its state, kernel wait channel, syscall and kernel stack, each only where readable",async()=>{
 const full=await scriptProcessWaitStateV1(4242,{platform:"linux",read:files({"/proc/4242/status":"Name:\tbun\nState:\tS (sleeping)\nPid:\t4242\n","/proc/4242/wchan":"futex_wait_queue","/proc/4242/syscall":"202 0x7f 0x80 0x0 0x0 0x0 0x0 0x7ffd 0x7f12\n","/proc/4242/stack":"[<0>] futex_wait_queue+0x3c/0x90\n[<0>] do_futex+0x1a4/0x2d0\n"}),run:none});
 expect(validate(full),JSON.stringify(validate.errors)).toBe(true);
 expect(full).toEqual({version:1,pid:4242,platform:"linux",state:"S (sleeping)",wchan:"futex_wait_queue",syscall:"202",stack:["[<0>] futex_wait_queue+0x3c/0x90","[<0>] do_futex+0x1a4/0x2d0"],sample:[],priority:null,cpuSeconds:null,ageSeconds:null,starved:false});
 const bare=await scriptProcessWaitStateV1(4242,{platform:"linux",read:files({"/proc/4242/status":"State:\tD (disk sleep)\n","/proc/4242/wchan":"0"}),run:none});
 expect(validate(bare)).toBe(true);expect(bare).toEqual({version:1,pid:4242,platform:"linux",state:"D (disk sleep)",wchan:null,syscall:null,stack:[],sample:[],priority:null,cpuSeconds:null,ageSeconds:null,starved:false});
});
test("a macOS child is named by ps state and wait channel and by the top of the call graph of sample, bounded in lines and width",async()=>{
 const calls:string[]=[],graph=["Analysis of sampling bun (pid 4242) every 1 milliseconds","Call graph:","    1000 Thread_1  DispatchQueue_1: com.apple.main-thread  (serial)","    + 1000 start  (in dyld) + 6992","    +   1000 __ulock_wait2  (in libsystem_kernel.dylib) + 8 "+"x".repeat(400),...Array.from({length:60},(_,at)=>"    + line "+at),"","Total number in stack (recursive counted multiple, when >=5):"].join("\n");
 const state=await scriptProcessWaitStateV1(4242,{platform:"darwin",read:()=>undefined,run:async(command,args)=>{calls.push(command+" "+args.join(" "));return command==="ps"?"S+  __ulock_wait2 31 0:01.50 05:10 bun\n":command==="sample"?graph:undefined;}});
 expect(validate(state),JSON.stringify(validate.errors)).toBe(true);
 expect(calls).toEqual(["ps -o stat=,wchan=,pri=,time=,etime=,comm= -p 4242","sample 4242 1"]);
 expect(state.state).toBe("S+");expect(state.wchan).toBe("__ulock_wait2");expect(state.syscall).toBeNull();expect([state.priority,state.cpuSeconds,state.ageSeconds,state.starved]).toEqual([31,1.5,310,false]);
 expect(state.sample).toHaveLength(24);expect(state.sample[0]).toContain("Thread_1");expect(state.sample[2]!.length).toBeLessThanOrEqual(200);expect(state.sample[2]).toContain("__ulock_wait2");
});
test("a platform or a failed read that gives nothing still yields a valid record, and the run record line carries the machine record after the prefix",async()=>{
 const state=await scriptProcessWaitStateV1(7,{platform:"win32",read:()=>undefined,run:none});
 expect(state).toEqual({version:1,pid:7,platform:"win32",state:null,wchan:null,syscall:null,stack:[],sample:[],priority:null,cpuSeconds:null,ageSeconds:null,starved:false});
 const line=await scriptProcessWaitStateRecordV1([7],{platform:"win32",read:()=>undefined,run:none});
 expect(line.startsWith(schema.definitions.Policy.const.waitState.recordPrefix)).toBe(true);expect(line.endsWith("\n")).toBe(true);
 expect(JSON.parse(line.slice(schema.definitions.Policy.const.waitState.recordPrefix.length))).toEqual(state);
 const many=await scriptProcessWaitStateRecordV1([1,2,3,4,5],{platform:"win32",read:()=>undefined,run:none});expect(many.trim().split("\n")).toHaveLength(3);
});
test.skipIf(process.platform==="win32")("a real parked child is named with its state, agreeing with an independent Python ps query",async()=>{
 const child=spawn("sleep",["30"],{stdio:"ignore"});
 try{
  await new Promise(done=>setTimeout(done,200));
  const state=await scriptProcessWaitStateV1(child.pid!);
  expect(validate(state),JSON.stringify(validate.errors)).toBe(true);expect(state.pid).toBe(child.pid);
  const oracle=spawnSync("python3",["-I","-c","import subprocess,sys\nprint(subprocess.run(['ps','-o','stat=','-p',sys.argv[1]],capture_output=True,text=True).stdout.strip())",String(child.pid)],{encoding:"utf8"}).stdout.trim();
  expect(oracle.length).toBeGreaterThan(0);expect(state.state?.[0]).toBe(oracle[0]);
 }finally{child.kill("SIGKILL");}
});

test("a runnable child at the background band that used almost no CPU for its age is starved by priority, and only then; the notice says so in both languages",async()=>{
 expect(scriptProcessStarvedV1("RN",4,1.05,425)).toBe(true);
 expect(scriptProcessStarvedV1("RN",31,1.05,425),"ordinary priority is not starvation").toBe(false);
 expect(scriptProcessStarvedV1("SN",4,1.05,425),"a sleeping child waits for something else").toBe(false);
 expect(scriptProcessStarvedV1("RN",4,40,425),"a child that got its CPU share is working").toBe(false);
 expect(scriptProcessStarvedV1("RN",4,0,20),"too young to judge").toBe(false);
 const state=await scriptProcessWaitStateV1(64698,{platform:"darwin",read:()=>undefined,run:async command=>command==="ps"?"RNs  - 4 0:01.05 07:05 bun\n":undefined});
 expect(validate(state),JSON.stringify(validate.errors)).toBe(true);
 expect([state.priority,state.cpuSeconds,state.ageSeconds,state.starved]).toEqual([4,1.05,425,true]);
 const notice=scriptProcessStarvedNoticeV1([state],["en","de"]);
 expect(notice).toContain("64698");expect(notice).toContain("starved by its scheduler priority");expect(notice).toContain("ausgehungert");
 expect(scriptProcessStarvedNoticeV1([{...state,starved:false}],["en","de"])).toBe("");
});
test("a ps clock is read like an independent Python parse of the same text",()=>{
 const samples=["0:01.05","07:05","1:02:03","1-02:03:04","12:00:00.50","abc",""];
 const model=JSON.parse(spawnSync("python3",["-I","-c","import json,re,sys\nout=[]\nfor s in json.loads(sys.argv[1]):\n    m=re.fullmatch(r'(?:(\\d+)-)?(?:(\\d+):)?(\\d+):(\\d+(?:\\.\\d+)?)',s)\n    out.append(None if not m else int(m[1] or 0)*86400+int(m[2] or 0)*3600+int(m[3])*60+float(m[4]))\nprint(json.dumps(out))",JSON.stringify(samples)],{encoding:"utf8"}).stdout);
 expect(samples.map(psClockSecondsV1)).toEqual(model);
});
