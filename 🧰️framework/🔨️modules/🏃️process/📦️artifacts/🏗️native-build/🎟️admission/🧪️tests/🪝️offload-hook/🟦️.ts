import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{chmodSync,existsSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{ADMISSION_POLICY_V1}from"../../🟦️.ts";
import permitted from"./🧫️permitted.json"with{type:"json"};

/** 🪝️ Contract: the Rust scheduler hook reads its setting, entry, local status, preview timeout and script from `Policy.offloadHook`, and probes (never admits) before it hands a unit over. */
const source=readFileSync(new URL("../../🦀️.rs",import.meta.url),"utf8"),constant=(name:string,type:string)=>new RegExp(`const ${name}: ${type} = (.+);`,"u").exec(source)?.[1];
const hook=(ADMISSION_POLICY_V1 as unknown as {offloadHook:{activeEnvironment:string;sessionEnvironment:string;launcherStem:string;scriptSuffix:string;modeEnvironment:string;neverMode:string;script:string;argument:string;localExit:number;probeMilliseconds:number}}).offloadHook;

test("the Rust hook constants equal the schema",()=>{
 expect(constant("OFFLOAD_MODE_ENVIRONMENT","&str")).toBe(JSON.stringify(hook.modeEnvironment));
 expect(constant("OFFLOAD_NEVER","&str")).toBe(JSON.stringify(hook.neverMode));
 expect(constant("OFFLOAD_ARGUMENT","&str")).toBe(JSON.stringify(hook.argument));
 expect(constant("OFFLOAD_SCRIPT","&str")).toBe(JSON.stringify(hook.script));
 expect(Number(constant("OFFLOAD_LOCAL_EXIT","i32"))).toBe(hook.localExit);
 expect(constant("OFFLOAD_PROBE","Duration")).toBe(`Duration::from_millis(${hook.probeMilliseconds.toLocaleString("en").replaceAll(",","_")})`);
});

test("the hook probes the broker without queueing and falls back to the refusal",()=>{
 expect(source).toContain('replacen("\\"op\\":\\"admit\\"", "\\"op\\":\\"probe\\""');
 expect(source).toContain('"\\"growthRequired\\":true"');
 expect(source).toMatch(/if exit_status\(&error\) != 1 \{ if let Some\(code\) = offloaded\(&rustc, &original\)/u);
});

/** 🛡️ Contract (the fork bomb of 2026-12-15, 2140 schedulers each started by the previous one): the hook starts the launcher only in the native session, as `repo`, outside a hook, off `never`, for a compiler operand. The Rust table equals the vectors and the independent model.
 * @see ./🐍️permitted.py */
test("the hook permission of the Rust scheduler equals the vectors and the independent model, so a hook can never start itself",()=>{
 expect(constant("OFFLOAD_ACTIVE_ENVIRONMENT","&str")).toBe(JSON.stringify(hook.activeEnvironment));
 expect(constant("OFFLOAD_SESSION_ENVIRONMENT","&str")).toBe(JSON.stringify(hook.sessionEnvironment));
 expect(constant("OFFLOAD_LAUNCHER_STEM","&str")).toBe(JSON.stringify(hook.launcherStem));
 expect(constant("OFFLOAD_SCRIPT_SUFFIX","&str")).toBe(JSON.stringify(hook.scriptSuffix));
 expect(source).toContain(".env(OFFLOAD_ACTIVE_ENVIRONMENT, \"1\")");
 expect(source).toContain("refusing to run the script");
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️permitted.py")],{input:JSON.stringify(permitted),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as boolean[],rows=[...source.matchAll(/^            \((None|Some\("[^"]*"\)), (true|false), (true|false), (None|Some\("[^"]*"\)), "([^"]*)", (true|false)\),$/gmu)];
 expect(rows.length).toBe(permitted.cases.length);
 permitted.cases.forEach((row,at)=>{
  const text=(value:string|null)=>value===null?"None":`Some(${JSON.stringify(value)})`,rust=rows[at]!;
  expect([rust[1],rust[2],rust[3],rust[4],rust[5],rust[6]],JSON.stringify(row)).toEqual([text(row.mode),String(row.active),String(row.session),text(row.stem),row.operand,String(row.permitted)]);
  expect(expected[at],JSON.stringify(row)).toBe(row.permitted);
 });
});

/** 🧯️ Process level: a probe invocation (`--cfg=procmacro2_build_probe`) through the built scheduler starts exactly one compiler, and a script operand is refused without starting anything. Runs against the newest built `semio-build-scheduler` of the checkout and skips when none exists yet. */
const built=(()=>{
 const root=join(import.meta.dir,"../../../../../../../../../.cache/b/r/m/t/p/s");
 if(!existsSync(root))return undefined;
 const rows=readdirSync(root).map(name=>join(root,name,"prototype/semio-build-scheduler")).filter(path=>existsSync(path));
 return rows.sort((left,right)=>statSync(right).mtimeMs-statSync(left).mtimeMs)[0];
})();

test.skipIf(built===undefined)("a probe invocation through the built scheduler starts exactly one compiler and a script operand starts none",()=>{
 const directory=mkdtempSync(join(tmpdir(),"hook-"));
 try{
  const count=join(directory,"count"),fake=join(directory,"rustc");
  writeFileSync(fake,`#!/bin/sh\necho x >> "${count}"\nexit 0\n`);chmodSync(fake,0o755);
  const environment={PATH:process.env.PATH??"",SEMIO_CARGO_WRAPPER:"1"};
  const probe=spawnSync(built!,[fake,"--cfg=procmacro2_build_probe","--crate-name=proc_macro2","probe.rs"],{env:environment,cwd:directory,encoding:"utf8",timeout:60000});
  expect(probe.status,probe.stderr).toBe(0);
  expect(readFileSync(count,"utf8").trim().split("\n").length).toBe(1);
  const script=join(directory,"x.ts");writeFileSync(script,"");
  const refused=spawnSync(built!,[script,"--crate-name=a","a.rs"],{env:environment,cwd:directory,encoding:"utf8",timeout:60000});
  expect(refused.status).toBe(2);
  expect(readFileSync(count,"utf8").trim().split("\n").length).toBe(1);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
