import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import scratch from "../🔣️.json" with {type:"json"};
import {tmpdir} from "node:os";
import {cargoAncestorFileV1,cargoScratchBaseV1,cargoScratchCandidatesV1,cargoScratchSessionV1} from "../🟦️.ts";

/** 🧱️ Scratch Cargo workspaces of the unit-cache tests sit where no enclosing configuration, workspace manifest or toolchain file reaches them. The language-agnostic table names each file and what it plants; Cargo and rustup themselves are the oracle: a build below a reached directory obeys the planted file, a build below the chosen base does not.
 * @see ../🟦️.ts */
const root=realpathSync(cargoScratchSessionV1()),cargo=process.env.SEMIO_TEST_CARGO??"cargo",isolated={CARGO_HOME:join(root,"cargo-home")};
const rustup=spawnSync("rustup",["--version"],{encoding:"utf8"}).status===0;
const plant=(directory:string,row:(typeof scratch.ancestorFiles)[number]):void=>{const path=join(directory,row.path),plan=scratch.plants[row.kind as keyof typeof scratch.plants];mkdirSync(dirname(path),{recursive:true});writeFileSync(path,row.path==="rust-toolchain"&&"legacyText" in plan?plan.legacyText:plan.text);};
const crate=(base:string):string=>{const directory=mkdtempSync(join(base,"ws-"));mkdirSync(join(directory,"src"));writeFileSync(join(directory,"Cargo.toml"),'[package]\nname = "scratch"\nversion = "0.1.0"\nedition = "2021"\n');writeFileSync(join(directory,"src","lib.rs"),"pub fn f() -> u8 { 1 }\n");return directory;};
const build=(directory:string,pinned:boolean)=>{const environment=Object.fromEntries(Object.entries(process.env).filter(([name])=>!/^(RUSTUP_TOOLCHAIN|RUSTC(_.*)?|RUSTFLAGS|CARGO_(BUILD_.*|TARGET_DIR|ENCODED_RUSTFLAGS|INCREMENTAL|UNSTABLE_.*))$/u.test(name)));return spawnSync(cargo,["build","--offline"],{cwd:directory,env:{...environment,...pinned&&process.env.RUSTUP_TOOLCHAIN!==undefined?{RUSTUP_TOOLCHAIN:process.env.RUSTUP_TOOLCHAIN}:{},RUSTUP_AUTO_INSTALL:"0",CARGO_TERM_COLOR:"never"},encoding:"utf8"});};

test("the system temporary directory is outside Cargo's reach, so the tables below start clean",()=>{
 expect(cargoAncestorFileV1(root,isolated)).toBeUndefined();
});

test("each enclosing file reaches a directory below it, the base is the first candidate nothing reaches, and a run reached everywhere is refused naming every file",()=>{
 const free=join(root,"free");
 scratch.ancestorFiles.forEach((row,index)=>{
  const covered=join(root,"r"+index,"co"),art=join(covered,"deep","art");plant(covered,row);
  expect(cargoAncestorFileV1(art,isolated)).toBe(join(covered,row.path));
  expect(cargoScratchBaseV1([art,free],isolated)).toBe(resolve(free));
  expect(cargoScratchBaseV1([undefined," ",free,art],isolated)).toBe(resolve(free));
  expect(()=>cargoScratchBaseV1([art],isolated)).toThrow(join(covered,row.path));
 });
},30_000);

test("a run reached through every candidate is refused naming each file in order, and an artifact directory in the clear is the base itself",()=>{
 const covered=join(root,"refuse","co"),other=join(root,"refuse","other"),clear=join(root,"clear","art");plant(covered,scratch.ancestorFiles[0]!);plant(other,scratch.ancestorFiles[2]!);
 expect(()=>cargoScratchBaseV1([join(covered,"art"),join(other,"tmp")],isolated)).toThrow(join(covered,".cargo/config.toml")+", "+join(other,"Cargo.toml"));
 expect(cargoScratchBaseV1([clear,join(root,"unused")],isolated)).toBe(clear);
});

test("Cargo's home configuration does not count, because Cargo reads it wherever it runs; the same file under any other home does",()=>{
 const home=join(root,"home"),art=join(home,"project","art");plant(home,scratch.ancestorFiles[0]!);
 expect(cargoAncestorFileV1(art,{CARGO_HOME:join(home,".cargo")})).toBeUndefined();
 expect(cargoAncestorFileV1(art,{CARGO_HOME:join(root,"elsewhere")})).toBe(join(home,".cargo/config.toml"));
});

for(const[index,row]of scratch.ancestorFiles.entries())(row.kind==="toolchain"?test.skipIf(!rustup):test)(`Cargo itself obeys a planted ${row.path} below the reached directory and not below the chosen base`,()=>{
 const covered=join(root,"o"+index,"co"),art=join(covered,"art"),evidence=scratch.plants[row.kind as keyof typeof scratch.plants].evidence;plant(covered,row);mkdirSync(art,{recursive:true});
 const reached=build(crate(art),row.kind!=="toolchain");expect(reached.status).not.toBe(0);expect(reached.stdout+reached.stderr).toContain(evidence);
 const chosen=build(crate(cargoScratchBaseV1([art,join(root,"o"+index,"free")])),true);expect(chosen.status,chosen.stderr).toBe(0);
},120_000);

test("the default candidates end in a system temporary directory that no checkout and no home encloses, so a test runner that puts both the artifact and the temporary directory inside a checkout still finds a clean base",()=>{
 expect(cargoScratchCandidatesV1({SEMIO_TEST_ARTIFACT_DIR:join(root,"art")},join(root,"tmp"),join(root,"system"))).toEqual([join(root,"art"),join(root,"tmp"),join(root,"system")]);
 const last=cargoScratchCandidatesV1({},tmpdir()).at(-1)!;
 expect(cargoAncestorFileV1(last,{CARGO_HOME:join(root,"cargo-home")}),"clean even with a foreign cargo home").toBeUndefined();
 const covered=join(root,"fallback","co");plant(covered,scratch.ancestorFiles[0]!);
 expect(cargoScratchBaseV1([join(covered,"art"),join(covered,"tmp"),join(root,"fallback-free")],isolated)).toBe(resolve(root,"fallback-free"));
});

test("a scratch session is a fresh directory below the base that its process removes when it exits, so the system fallback never fills up",()=>{
 const base=join(root,"session-base"),script=join(root,"session.ts");
 writeFileSync(script,`import {cargoScratchSessionV1} from ${JSON.stringify(resolve(import.meta.dir,"../🟦️.ts"))};import {writeFileSync} from "node:fs";const session=cargoScratchSessionV1([${JSON.stringify(base)}]);writeFileSync(session+"/probe","x");console.log(session);`);
 const run=spawnSync(process.execPath,[script],{encoding:"utf8"}),session=run.stdout.trim();
 expect(run.status,run.stderr).toBe(0);expect(dirname(session)).toBe(resolve(base));expect(existsSync(session),"removed at exit").toBe(false);
 const mine=cargoScratchSessionV1([base]);expect(existsSync(mine)).toBe(true);
});

test("a scratch session names the toolchain of the repository, because a workspace outside every checkout has no toolchain file and would build with the default toolchain (another Cargo with another target layout)",()=>{
 const script=join(root,"toolchain.ts"),pinned=/^\s*channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(resolve(import.meta.dir,"../../../../../../../../../../../rust-toolchain.toml"),"utf8"))![1]!;
 writeFileSync(script,`import {cargoScratchSessionV1} from ${JSON.stringify(resolve(import.meta.dir,"../🟦️.ts"))};cargoScratchSessionV1([${JSON.stringify(join(root,"toolchain-base"))}]);console.log(process.env.RUSTUP_TOOLCHAIN);`);
 const environment=Object.fromEntries(Object.entries(process.env).filter(([name])=>name!=="RUSTUP_TOOLCHAIN"));
 expect(spawnSync(process.execPath,[script],{encoding:"utf8",env:environment}).stdout.trim()).toBe(pinned);
 expect(spawnSync(process.execPath,[script],{encoding:"utf8",env:{...environment,RUSTUP_TOOLCHAIN:"custom"}}).stdout.trim(),"an explicit choice wins").toBe("custom");
});
