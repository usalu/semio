import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createReadyProbesV1,READY_PROBE_NEEDS_V1,readyProbeEnvironmentV1,readyProbeFaultV1} from "../🔬️probe/🟦️.ts";

/** 🔬️ A probe round answers per capability and is repeated only after ten minutes. */
test("a probe round names the broken capability and is cached",async()=>{
 let now=0,calls=0;
 const read=createReadyProbesV1({root:".",environment:{},repo:()=>"/bin/repo",now:()=>now,run:async(program,args)=>{calls++;return args[0]==="metadata"?"registry not mounted":null;}});
 expect(read()).toBeUndefined();await Bun.sleep(5);
 expect(read()).toEqual({repo:null,toolchain:null,dependencies:null,workspace:"cargo metadata: registry not mounted"});
 const after=calls;now=599_999;read();await Bun.sleep(5);expect(calls).toBe(after);
 now=600_000;read();await Bun.sleep(5);expect(calls).toBeGreaterThan(after);
});

test("a probe fault is the last line that names an error",()=>{
 expect(readyProbeFaultV1("error: process didn't exit successfully\n--- stderr\n  error: refused\n  run it through the launcher\n","x")).toBe("error: refused");
 expect(readyProbeFaultV1("command not found\n\n","x")).toBe("command not found");
 expect(readyProbeFaultV1("","x")).toBe("x");
});

test("a probe runs under the brakes, so it can replace no repo and install no toolchain",async()=>{
 const seen:NodeJS.ProcessEnv[]=[],read=createReadyProbesV1({root:".",environment:{PATH:"p",SEMIO_REPO_SELF_REINSTALL:"on"},repo:()=>"/bin/repo",now:()=>0,run:async(_program,_args,_root,environment)=>{seen.push(environment);return null;}});
 read();await Bun.sleep(5);
 expect(seen.length).toBeGreaterThan(0);
 for(const environment of seen)expect([environment.PATH,environment.SEMIO_REPO_SELF_REINSTALL,environment.RUSTUP_AUTO_INSTALL]).toEqual(["p","off","0"]);
});

/** 📦️ The real command against a registry of this test: `bun` told to install asks it for the missing package (the control, by flag, because without one `bun` installs only where no folder above has packages), the declared probe never does. */
test("the dependencies probe of a checkout without packages fails and fetches nothing",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-probe-")),asked:string[]=[],registry=Bun.serve({port:0,hostname:"127.0.0.1",fetch:request=>{asked.push(new URL(request.url).pathname);return new Response("",{status:404});}});
 try{
  const environment={...readyProbeEnvironmentV1(process.env),BUN_INSTALL_CACHE_DIR:join(root,"cache"),BUN_CONFIG_REGISTRY:registry.url.href,NPM_CONFIG_REGISTRY:registry.url.href};
  const exit=async(args:readonly string[]):Promise<number>=>Bun.spawn([process.execPath,...args],{cwd:root,env:environment,stdout:"ignore",stderr:"ignore"}).exited;
  const [program,...declared]=READY_PROBE_NEEDS_V1.dependencies!.commands[0]!,probe=declared.map(part=>part.replaceAll('"typescript"','"semio-absent-package"'));
  expect([program,probe[0]]).toEqual(["bun","--no-install"]);expect(probe).not.toEqual(declared);
  expect(await exit(probe)).not.toBe(0);expect(asked).toEqual([]);
  expect(await exit(["--install=fallback",...probe.slice(1)])).not.toBe(0);expect(asked.length).toBeGreaterThan(0);
 }finally{await registry.stop(true);rmSync(root,{recursive:true,force:true});}
},60000);

/** 📦️ Packages of a folder above the checkout prove nothing about the checkout, although module resolution finds them. */
test("the dependencies probe needs the packages of the checkout itself, not those of a folder above it",async()=>{
 const above=mkdtempSync(join(tmpdir(),"ready-probe-above-")),checkout=join(above,"checkout");
 const install=(root:string):void=>{for(const name of ["typescript","nx"]){const at=join(root,"node_modules",name);mkdirSync(at,{recursive:true});writeFileSync(join(at,"package.json"),JSON.stringify({name,version:"1.0.0",main:"index.js"}));writeFileSync(join(at,"index.js"),"");}};
 try{
  mkdirSync(checkout);install(above);
  const exit=async():Promise<number>=>Bun.spawn([process.execPath,...READY_PROBE_NEEDS_V1.dependencies!.commands[0]!.slice(1)],{cwd:checkout,env:readyProbeEnvironmentV1(process.env),stdout:"ignore",stderr:"ignore"}).exited;
  expect(await exit()).not.toBe(0);
  install(checkout);
  expect(await exit()).toBe(0);
 }finally{rmSync(above,{recursive:true,force:true});}
},60000);
