import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {cargoScratchBaseV1} from "../../../🧪️tests/🏖️scratch/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 🔁️ Contract: a pass of a build that follows a failed one reuses every unit that finished, and an unchanged pass runs no compiler, also for path dependencies of a workspace below the checkout root, which compile in the frame of the checkout: under `checksum-freshness` Cargo takes such a unit for stale unless every source of its dependency file carries its checksum under the same spelling. Cargo's own verdicts are the oracle.
 * @see https://doc.rust-lang.org/cargo/reference/unstable.html#checksum-freshness */
const here=fileURLToPath(new URL(".",import.meta.url)),script=resolve(here,"../../../📜️script.ts"),cargo=process.env.SEMIO_TEST_CARGO??"cargo";
const pinned=/^\s*channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(resolve(here,"../../../../../../../../../../../rust-toolchain.toml"),"utf8"))![1]!;
const scratch:string[]=[];
afterAll(()=>{if(!process.env.SEMIO_TEST_KEEP)for(const path of scratch)rmSync(path,{recursive:true,force:true});});

function file(path:string,text:string):void{mkdirSync(resolve(path,".."),{recursive:true});writeFileSync(path,text);}
const manifest=(name:string,dependencies:readonly string[],prefix:string)=>`[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n[dependencies]\n${dependencies.map(dependency=>`${dependency} = { path = "${prefix}${dependency}" }\n`).join("")}`;

test.skipIf(process.platform==="win32")("a retry compiles only what had not finished, and the pass after it compiles nothing",()=>{
 const root=realpathSync(mkdtempSync(join(cargoScratchBaseV1(),"rr-")));scratch.push(root);
 const checkout=join(root,"ws"),application=join(checkout,fixture.workspace),cache=join(root,"cache"),laneRoot=join(cache,"l","l1");mkdirSync(laneRoot,{recursive:true});
 file(join(checkout,"Cargo.toml"),`[workspace]\nmembers = []\n`);
 file(join(checkout,".cargo","config.toml"),`[unstable]\nchecksum-freshness = true\n`);
 for(const library of fixture.libraries){
  file(join(checkout,"lib",library.name,"Cargo.toml"),manifest(library.name,library.dependencies,"../"));
  file(join(checkout,"lib",library.name,"src","lib.rs"),`pub fn value() -> u32 { ${library.dependencies.map(dependency=>`${dependency}::value() + `).join("")}1 }\n`);
 }
 file(join(application,"Cargo.toml"),"[workspace]\n"+manifest(fixture.program,[fixture.libraries.at(-1)!.name],"../lib/"));
 file(join(application,"src","main.rs"),fixture.broken);
 const environment:Record<string,string|undefined>={...process.env,RUSTC_WRAPPER:process.execPath,RUSTC:script,SEMIO_UNIT_CACHE_ROOT:cache,SEMIO_UNIT_CACHE_LANE:"l1",SEMIO_UNIT_CACHE_LANE_ROOT:laneRoot,SEMIO_UNIT_CACHE_SLOTS:"4",SEMIO_UNIT_CACHE_TOOLCHAIN:"test-toolchain",SEMIO_UNIT_CACHE_INNER:JSON.stringify(["rustc"]),SEMIO_CAS_ROOT:join(root,"cas"),CARGO_TARGET_DIR:join(laneRoot,"t"),CARGO_BUILD_BUILD_DIR:join(laneRoot,"b"),CARGO_TERM_COLOR:"never",CARGO_INCREMENTAL:"0",RUSTUP_TOOLCHAIN:pinned};
 for(const key of Object.keys(environment))if(key.startsWith("SEMIO_FLEET_")||key.startsWith("SEMIO_REMOTE_CACHE_")||key==="SEMIO_WORKSPACE_ROOT"||key==="SEMIO_UNIT_CACHE_WORKSPACE_ROOT")delete environment[key];
 for(const key of["RUSTC_WORKSPACE_WRAPPER","CARGO_BUILD_RUSTC_WRAPPER","CARGO_MAKEFLAGS","MAKEFLAGS","MFLAGS","RUSTFLAGS","CARGO_ENCODED_RUSTFLAGS"])delete environment[key];
 const events=():string[]=>{const directory=join(cache,"x");return existsSync(directory)?readdirSync(directory).flatMap(name=>readFileSync(join(directory,name),"utf8").split("\n").filter(Boolean).map(line=>(JSON.parse(line) as {crate:string}).crate)):[];};
 const pass=()=>{const before=events().length,run=spawnSync(cargo,["build","-v"],{cwd:application,env:environment as NodeJS.ProcessEnv,encoding:"utf8",maxBuffer:1<<26});return{status:run.status,output:run.stderr,invoked:[...new Set(events().slice(before))]};};
 const verdicts=(output:string,word:string)=>[...new Set(output.split("\n").flatMap(line=>{const match=/^\s+(Fresh|Dirty|Compiling) (\S+) /u.exec(line);return match&&match[1]===word?[match[2]!]:[];}))].sort();
 const finished=fixture.libraries.map(library=>library.name).sort();

 const first=pass();expect(first.status,first.output).not.toBe(0);expect(first.invoked).toEqual(expect.arrayContaining(finished));
 file(join(application,"src","main.rs"),fixture.repaired);
 const second=pass();expect(second.status,second.output).toBe(0);
 expect(second.invoked,second.output).toEqual([fixture.program]);expect(verdicts(second.output,"Fresh"),second.output).toEqual(finished);
 const third=pass();expect(third.status,third.output).toBe(0);
 expect({invoked:third.invoked,compiling:verdicts(third.output,"Compiling")},third.output).toEqual({invoked:[],compiling:[]});
 expect(spawnSync(join(laneRoot,"t","debug",fixture.program),{encoding:"utf8"}).stdout.trim()).toBe(fixture.output);
},300000);
