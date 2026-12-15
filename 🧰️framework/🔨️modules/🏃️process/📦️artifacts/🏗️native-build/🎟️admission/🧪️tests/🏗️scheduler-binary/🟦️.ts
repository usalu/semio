import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,rmSync}from"node:fs";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{hermeticRustV1,hermeticScratchRootV1,systemHermeticHostV1,type HermeticHostV1}from"../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";

/** 🏗️ How a test obtains the Rust scheduler binary: `rustc` compiles the scheduler source alone, `cargo` builds the crate of the product (`semio-build-scheduler`). */
export type SchedulerRecipeV1="rustc"|"cargo";

const source=fileURLToPath(new URL("../../🦀️.rs",import.meta.url)),manifest=fileURLToPath(new URL("../../📦️packages/🦀️rust/Cargo.toml",import.meta.url));
const memo=new Map<SchedulerRecipeV1,Promise<string|undefined>>();

/** 🔨️ Compiles the scheduler once for the caller: the program the port binds (`SEMIO_TEST_SCHEDULER`) when it binds one, else a build with the compiler of the pinned nightly toolchain (`RUSTC` overrides the repository's `build.rustc`, which names the repository's ingress script, and `RUSTC_WRAPPER` is empty; the toolchain of `rust-toolchain.toml` through the registry, never the `PATH` or machine default, which is stable and refuses `trim-paths`) in a scratch directory of the port. The build is not part of any test: a file awaits it where it is loaded, so no test timeout counts the compiler and a loaded host changes nothing. Answers `undefined` on a platform without the scheduler or a checkout without its source.
 * @see ../../🦀️.rs */
export function builtSchedulerV1(recipe:SchedulerRecipeV1,host:HermeticHostV1=systemHermeticHostV1):Promise<string|undefined>{
 const bound=host.environment.SEMIO_TEST_SCHEDULER;
 if(bound)return Promise.resolve(bound);
 if(host.platform==="win32"||!existsSync(recipe==="rustc"?source:manifest))return Promise.resolve(undefined);
 const shared=host===systemHermeticHostV1,known=shared?memo.get(recipe):undefined;
 if(known)return known;
 const built=Promise.resolve().then(()=>{
  const scratch=mkdtempSync(join(hermeticScratchRootV1("scheduler-"+recipe,host),"sb-")),rust=hermeticRustV1({},host);
  process.once("exit",()=>rmSync(scratch,{recursive:true,force:true}));
  if(recipe==="rustc"){
   const binary=join(scratch,"semio-build-scheduler"),run=spawnSync(rust.rustc,["--edition=2024","--crate-name","semio_build_scheduler","-Cdebuginfo=0",source,"-o",binary],{cwd:scratch,env:rust.environment,encoding:"utf8"});
   if(run.status!==0)throw Error("Scheduler compile failed: "+run.stderr);
   return binary;
  }
  const target=join(scratch,"target");mkdirSync(target,{recursive:true});
  const run=spawnSync(rust.cargo,["build","--release","--locked","--manifest-path",manifest,"--bins"],{cwd:dirname(manifest),env:{...rust.environment,RUSTC:rust.rustc,CARGO_TARGET_DIR:target},encoding:"utf8"});
  if(run.status!==0)throw Error("Scheduler build failed: "+run.stderr);
  return join(target,"release","semio-build-scheduler");
 });
 if(shared)memo.set(recipe,built);
 return built;
}
