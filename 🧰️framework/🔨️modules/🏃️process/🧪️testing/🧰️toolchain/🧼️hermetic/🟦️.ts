import{findToolV1}from"../../../🧰️tools/📖️registry/🟦️.ts";
import{resolveRegisteredToolV1}from"../../../🧰️tools/🏃️run/🟦️.ts";
import{toolEnvironmentNameMatchesV1}from"../../../🧰️tools/🌿️environment/🟦️.ts";
import{toolRootV1}from"../../../🧰️tools/🔎️resolve/🟦️.ts";
import{pinnedRustToolchainV1}from"../📌️pinned/🟦️.ts";
import{testScratchRootV1}from"../../🏖️sandbox/📁️root/🟦️.ts";
import protocol from"./🔣️.json"with{type:"json"};

type Values=Readonly<Record<string,string|undefined>>;

/** 🔌️ What a hermetic test reads of the machine: its environment and platform, replaceable so a test fills the port with a fixture and no host variable leaks into it. */
export type HermeticHostV1=Readonly<{environment:Values;platform:NodeJS.Platform}>;

/** 🏠️ The one place a test environment reads the process environment of the machine; every other test file takes a {@link HermeticHostV1}. */
export const systemHermeticHostV1:HermeticHostV1=Object.freeze({environment:process.env,platform:process.platform});

/** 🎟️ The invocation envelope the runner issued to this test process (the signed script-process variables and the build mode it was started with): the test receives it to prove an actual issued admission, it never forwards it into a child, whose environment is {@link hermeticEnvironmentV1}. */
export const hermeticInvocationEnvironmentV1=(host:HermeticHostV1=systemHermeticHostV1):Values=>host.environment;

/** 🧼️ The environment a test child starts with: only the machine facts of the `keep` list reach it (the path, the home and temporary directories, the locale), then exactly what the caller passes, and a passed `undefined` removes a variable; no `SEMIO_*`, `CARGO_*`, `RUSTUP_*` or compiler flag of the host survives unless it is passed.
 * @see ./🔣️.json */
export function hermeticEnvironmentV1(passed:Values={},host:HermeticHostV1=systemHermeticHostV1):Record<string,string>{
 const result:Record<string,string>={};
 for(const[name,value]of Object.entries(host.environment))if(value!==undefined&&protocol.keep.some(pattern=>toolEnvironmentNameMatchesV1(pattern,name,host.platform)))result[name]=value;
 for(const[name,value]of Object.entries(passed)){if(value===undefined)delete result[name];else result[name]=value;}
 return result;
}

/** 🏠️ The checkout the tools and pins of this repository belong to, found from this file and never from the environment of the host. */
export const hermeticRootV1=():string=>toolRootV1(import.meta.dirname,{});

/** 🦀️ The Rust toolchain a hermetic test runs on: the pinned channel, the environment that selects it, and the `cargo` and `rustc` programs the tool registry resolves for this checkout (never the `PATH` default or the machine's default channel). */
export type HermeticRustV1=Readonly<{channel:string;environment:Record<string,string>;cargo:string;rustc:string}>;

/** 🦀️ Builds {@link HermeticRustV1}: the scrubbed environment plus the install locators, the toolchain pin of `rust-toolchain.toml`, a closed compiler wrapper and offline Cargo, then the caller's values; an incoming `RUSTUP_TOOLCHAIN` that disagrees with the pin is refused.
 * @see ../📌️pinned/🟦️.ts */
export function hermeticRustV1(passed:Values={},host:HermeticHostV1=systemHermeticHostV1,root:string=hermeticRootV1()):HermeticRustV1{
 const located:Record<string,string>={};
 for(const name of protocol.locators){const value=host.environment[name];if(value!==undefined&&value!=="")located[name]=value;}
 const base=hermeticEnvironmentV1({...located,...protocol.rust.fixed,...passed},host),pin=pinnedRustToolchainV1(root,base),entry=findToolV1("cargo")!;
 const environment={...base,...pin.environment};
 const program=(command:string):string=>{const found=resolveRegisteredToolV1(entry,root,{command,env:environment});if(found.command===null)throw Error(`tool cargo (${command}) is missing: ${found.tried.join(", ")}`);return found.command;};
 return Object.freeze({channel:pin.channel,environment,cargo:program("cargo"),rustc:program("rustc")});
}

/** 🗂️ The scratch directory of a hermetic test: the artifact directory the runner binds in the port, else the sandbox of this process. */
export const hermeticScratchRootV1=(route:string,host:HermeticHostV1=systemHermeticHostV1):string=>testScratchRootV1(route,host.environment);
