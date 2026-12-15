import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import Ajv from"ajv";
import protocol from"../🔣️.json"with{type:"json"};
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import{hermeticEnvironmentV1,hermeticRustV1,hermeticScratchRootV1,systemHermeticHostV1,type HermeticHostV1}from"../🟦️.ts";
import{requireTestToolV1}from"../../🟦️.ts";

/** 🧼️ A hermetic test child sees only the machine facts it needs and the values its test passes: a host that sets every toolchain, endpoint and flag variable changes nothing, and the pinned Rust toolchain is chosen whatever the host default is. */
const hostile:HermeticHostV1=Object.freeze({platform:"linux",environment:{PATH:"/usr/bin:/bin",HOME:"/home/h",TMPDIR:"/tmp/h",LC_ALL:"C",LANG:"en_US.UTF-8",SEMIO_REMOTE_CACHE_ENDPOINT:"http://real-fleet.example:6094",SEMIO_TOOL_CARGO:"/host/cargo",SEMIO_WORKSPACE_ROOT:"/host/checkout",CARGO_HOME:"/host/cargo-home",CARGO_BUILD_TARGET:"wasm32-unknown-unknown",RUSTUP_TOOLCHAIN:"stable",RUSTUP_HOME:"/host/rustup",RUSTFLAGS:"--cfg hostile",RUSTC_WRAPPER:"/host/wrapper",MAKEFLAGS:"-j99",BUN_INSTALL:"/host/bun"}});

test("the hermetic protocol is closed by its schema",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(schema,protocol),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate(schema,{...protocol,extra:1})).toBe(false);
 expect(ajv.validate(schema,{...protocol,keep:[]})).toBe(false);
});

test("only the kept machine facts and the passed values reach a child, and a passed undefined removes one; an independent Python oracle selects the same names",()=>{
 const actual=hermeticEnvironmentV1({SEMIO_LANGUAGE:"en",HOME:undefined,CARGO_TARGET_DIR:"/scratch/t"},hostile);
 expect(actual).toEqual({PATH:"/usr/bin:/bin",TMPDIR:"/tmp/h",LC_ALL:"C",LANG:"en_US.UTF-8",SEMIO_LANGUAGE:"en",CARGO_TARGET_DIR:"/scratch/t"});
 const run=spawnSync(requireTestToolV1("python"),["-I","-c","import fnmatch,json,sys\nd=json.load(sys.stdin)\nprint(json.dumps(sorted(n for n in d['environment'] if any(fnmatch.fnmatchcase(n,p) for p in d['keep']))))"],{input:JSON.stringify({keep:protocol.keep,environment:hostile.environment}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(Object.keys(hermeticEnvironmentV1({},hostile)).sort()).toEqual(JSON.parse(run.stdout));
 expect(hermeticEnvironmentV1({},{platform:"win32",environment:{Path:"C:\\x",SystemRoot:"C:\\w",SEMIO_X:"1"}})).toEqual({Path:"C:\\x",SystemRoot:"C:\\w"});
});

test("the Rust environment selects the pinned toolchain whatever the host selects, keeps only the install locator of the host and refuses a disagreeing selection",()=>{
 const rust=hermeticRustV1({},hostile);
 expect(rust.environment.RUSTUP_TOOLCHAIN).toBe(rust.channel);
 expect(rust.channel).toMatch(/^nightly-\d{4}-\d{2}-\d{2}$/u);
 expect(rust.environment.RUSTUP_HOME).toBe("/host/rustup");
 for(const name of["SEMIO_REMOTE_CACHE_ENDPOINT","SEMIO_TOOL_CARGO","SEMIO_WORKSPACE_ROOT","CARGO_HOME","CARGO_BUILD_TARGET","RUSTFLAGS","MAKEFLAGS","BUN_INSTALL"])expect(rust.environment[name],name).toBeUndefined();
 expect(rust.environment.RUSTC_WRAPPER).toBe("");expect(rust.environment.CARGO_NET_OFFLINE).toBe("true");
 expect(rust.cargo).not.toBe("/host/cargo");
 expect(()=>hermeticRustV1({RUSTUP_TOOLCHAIN:"stable"},hostile)).toThrow();
 expect(hermeticRustV1({RUSTUP_TOOLCHAIN:rust.channel},hostile).channel).toBe(rust.channel);
});

test("the resolved cargo and rustc run the pinned nightly from a directory outside the checkout, where the machine default would be stable",()=>{
 const scratch=mkdtempSync(join(tmpdir(),"hermetic-rust-")),rust=hermeticRustV1({},systemHermeticHostV1);
 try{
  for(const program of[rust.cargo,rust.rustc]){
   const run=spawnSync(program,["--version"],{cwd:scratch,env:rust.environment,encoding:"utf8"});
   expect(run.status,run.stderr).toBe(0);expect(run.stdout).toContain("nightly");
  }
  const date=/nightly-(\d{4}-\d{2}-\d{2})/u.exec(rust.channel)![1]!;
  const verbose=spawnSync(rust.rustc,["-vV"],{cwd:scratch,env:rust.environment,encoding:"utf8"});
  expect(verbose.stdout).toMatch(/commit-date: \d{4}-\d{2}-\d{2}/u);
  expect(new Date(/commit-date: (\S+)/u.exec(verbose.stdout)![1]!).getTime()).toBeLessThanOrEqual(new Date(date).getTime()+86400000);
 }finally{rmSync(scratch,{recursive:true,force:true});}
});

test("the scratch root follows the artifact directory of the port",()=>{
 const scratch=mkdtempSync(join(tmpdir(),"hermetic-port-"));
 try{expect(hermeticScratchRootV1("hermetic",{platform:"linux",environment:{SEMIO_TEST_ARTIFACT_DIR:scratch}})).toBe(scratch);}finally{rmSync(scratch,{recursive:true,force:true});}
});
