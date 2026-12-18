import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {CargoManifestRefusedV1,cargoManifestGateV1,type CargoManifestPortV1} from "../🟦️.ts";
import {reportBoundaryErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import cases from "./🧫️fixtures/🔣️cases.json" with {type:"json"};
import scoped from "./🧫️fixtures/🔣️scoped.json" with {type:"json"};

/** 🚧️ Contract: for every language-agnostic fixture case the gate's verdict equals the verdict of real `cargo metadata --no-deps --offline` (the third-party oracle), a failure names the offending manifest and Cargo's message in en and de, an unchanged manifest set skips Cargo through the stamp, and a transient failure is re-checked once after the settle pause. */
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
function findCargo():string|undefined{
 if(process.env.SEMIO_TEST_CARGO)return process.env.SEMIO_TEST_CARGO;
 for(const root of[process.env.SEMIO_TEST_CHECKOUT,"/Users/ueli/Documents/semio"]){
  if(root===undefined)continue;
  try{
   const channel=/^channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(join(root,"rust-toolchain.toml"),"utf8"))?.[1],base=join(process.env.RUSTUP_HOME??join(homedir(),".rustup"),"toolchains"),name=readdirSync(base).find(entry=>channel!==undefined&&entry.startsWith(channel));
   if(name!==undefined&&existsSync(join(base,name,"bin","cargo")))return join(base,name,"bin","cargo");
  }catch{}
 }
 return undefined;
}
const cargo=findCargo(),real=cargo===undefined?test.skip:test;
const make=(files:Readonly<Record<string,string|undefined>>)=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"gate-")));scratch.push(root);
 for(const [path,text] of Object.entries(files)){if(text===undefined)continue;mkdirSync(join(root,dirname(path)),{recursive:true});writeFileSync(join(root,path),text);}
 return {root,state:join(root,"..",".gate-state-"+process.pid+"-"+scratch.length)};
};
const realPort:CargoManifestPortV1=async(args,cwd)=>{
 const result=spawnSync(cargo!,[...args],{cwd,encoding:"utf8",env:{...process.env,PATH:dirname(cargo!)+":"+process.env.PATH}});
 return {status:result.status,stderr:result.stderr};
};
const noSleep=async()=>undefined;
const lines=()=>{const rows:string[]=[];return {rows,write:(line:string)=>{rows.push(line);}};};

for(const row of cases){
 real("fixture: "+row.name,async()=>{
  const {root,state}=make(row.files),sink=lines();scratch.push(state);
  const oracle=await realPort(["metadata","--no-deps","--offline","--format-version","1","--manifest-path",join(root,"Cargo.toml")],root);
  expect(oracle.status===0?"passed":"failed").toBe(row.expect.state);
  const outcome=await cargoManifestGateV1({root,args:["run","x"],port:realPort,sleep:noSleep,stateRoot:state,write:sink.write});
  expect(outcome.state).toBe((row.expect.state) as never);
  if(row.expect.state==="failed"){
   expect(outcome.manifest).toBe(row.expect.manifest);
   expect(outcome.message).toContain(row.expect.message!);
   expect(outcome.text).toContain("Cargo manifest refused: "+row.expect.manifest);
   expect(outcome.text).toContain("Cargo-Manifest abgelehnt: "+row.expect.manifest);
   expect(outcome.attempts).toBe(2);
  }
 },60000);
}

/** 🎯️ Contract: a command is only refused for the Cargo closure it needs. For every scoped fixture the verdict equals the expectation, a TypeScript-only target never asks Cargo, a broken or missing member outside the closure is a notice (`held`, in both languages) and never a refusal, and real `cargo metadata` (the third-party oracle) accepts the tree without the held back members exactly when the gate passed and refuses the tree as it is exactly when the gate failed. */
for(const row of scoped){
 test("scoped: "+row.name,async()=>{
  const {root,state}=make(row.files),sink=lines();scratch.push(state);let calls=0;
  const counting:CargoManifestPortV1=async(args,cwd,signal)=>{calls++;return realPort(args,cwd,signal);};
  const outcome=await cargoManifestGateV1({root,cwd:root,args:row.args,port:cargo===undefined?async()=>({status:0,stderr:""}):counting,sleep:noSleep,stateRoot:state,write:sink.write});
  expect(outcome.state).toBe(row.expect.state as never);
  if(cargo!==undefined)expect(calls).toBe(row.expect.cargoCalls);
  if(row.expect.state==="skipped")expect(sink.rows).toEqual([]);
  if("manifest" in row.expect)expect(outcome.manifest).toBe(row.expect.manifest);
  if("held" in row.expect){
   expect(outcome.held).toEqual(row.expect.held);
   const notice=sink.rows.find(line=>line.includes("held back"));
   expect(notice).toContain("Cargo workspace member(s)");expect(notice).toContain("Cargo-Workspace-Mitglied");expect(notice).toContain(dirname((row.expect as {held:string[]}).held[0]!));
  }else expect(outcome.held).toBeUndefined();
 },60000);
 if(row.oracle!==null)real("scoped oracle: "+row.name,async()=>{
  const reduced=make({...row.files,"Cargo.toml":row.files["Cargo.toml"]!.replace(/members = (\[.*\])/u,(_all,list:string)=>"members = "+JSON.stringify((JSON.parse(list) as string[]).filter(member=>!row.oracle!.without.includes(member))))});
  const verdict=await realPort(["metadata","--no-deps","--offline","--format-version","1","--manifest-path",join(reduced.root,"Cargo.toml")],reduced.root);
  expect(verdict.status===0).toBe(row.oracle!.passes);
  expect(row.oracle!.passes).toBe(row.expect.state==="passed");
 },60000);
}

test("an unchanged manifest set skips Cargo; an edited manifest checks again",async()=>{
 const valid=cases[0]!,{root,state}=make(valid.files);scratch.push(state);let calls=0;
 const port:CargoManifestPortV1=async()=>{calls++;return {status:0,stderr:""};};
 expect((await cargoManifestGateV1({root,args:["run"],port,sleep:noSleep,stateRoot:state})).state).toBe("passed");
 expect(calls).toBe(1);
 expect((await cargoManifestGateV1({root,args:["run"],port,sleep:noSleep,stateRoot:state})).state).toBe("unchanged");
 expect(calls).toBe(1);
 writeFileSync(join(root,"crates/a/Cargo.toml"),valid.files["crates/a/Cargo.toml"]+"\n# edited\n");
 expect((await cargoManifestGateV1({root,args:["run"],port,sleep:noSleep,stateRoot:state})).state).toBe("passed");
 expect(calls).toBe(2);
});

test("a failed check leaves no stamp and a transient failure passes after one settle",async()=>{
 const {root,state}=make(cases[0]!.files);scratch.push(state);const pauses:number[]=[];let calls=0;
 const port:CargoManifestPortV1=async()=>++calls===1?{status:101,stderr:"error: failed to parse manifest at `"+join(root,"crates/a/Cargo.toml")+"`\n"}:{status:0,stderr:""};
 const outcome=await cargoManifestGateV1({root,args:["run"],port,sleep:async ms=>{pauses.push(ms);},stateRoot:state});
 expect([outcome.state,outcome.attempts,calls,pauses]).toEqual(["passed",2,2,[10000]]);
 const refused=await cargoManifestGateV1({root:make(cases[0]!.files).root,args:["run"],port:async()=>({status:101,stderr:"error: failed to parse manifest at `x/Cargo.toml`"}),sleep:noSleep,stateRoot:state+"b"});
 expect(refused.state).toBe("failed");scratch.push(state+"b");
 for(const language of ["en","de"] as const){const lines:string[]=[],codes:number[]=[];reportBoundaryErrorV1(new CargoManifestRefusedV1(refused.texts!),{environment:{SEMIO_LANGUAGE:language},osLanguages:()=>[],write:line=>lines.push(line),setExitCode:code=>codes.push(code)});expect(lines).toEqual([refused.texts![language]]);expect(codes).toEqual([1]);expect(refused.texts![language]).toContain("x/Cargo.toml");}
 expect(existsSync(state+"b")).toBe(false);
});

test("commands without Cargo work and cancellation",async()=>{
 const {root,state}=make(cases[0]!.files);scratch.push(state);let calls=0;
 const port:CargoManifestPortV1=async()=>{calls++;return {status:0,stderr:""};};
 expect((await cargoManifestGateV1({root,args:["show-projects"],port,stateRoot:state})).state).toBe("skipped");
 expect(calls).toBe(0);
 const controller=new AbortController();controller.abort(new Error("cancelled"));
 await expect(cargoManifestGateV1({root,args:["run"],port,signal:controller.signal,stateRoot:state})).rejects.toThrow("cancelled");
});

/** 🧱️ Contract: the gate's default Cargo port loads no script provider, so its source closure carries no provider module and it runs inside the minimal pinned command closure. */
test("the gate's source closure carries no script provider module",async()=>{
 const{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1}=await import("../../../🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts");
 const root=join(import.meta.dir,"../../../../../../../../.."),entry=join("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🚧️manifest-gate","🟦️.ts");
 const paths=[...nxAuthorizerCapturedBytesV1(await captureNxAuthorizerSourcesV1(root,entry,new AbortController().signal,{installed:true})).keys()];
 expect(paths).toContain(entry);
 expect(paths.filter(path=>path.includes("🛠️repository-tooling")||path.includes("/🔌️provider/"))).toEqual([]);
},120000);
