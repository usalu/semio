import {afterAll} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import scratch from "./🔣️.json" with {type:"json"};

const canonical=(path:string):string=>{try{return realpathSync(path);}catch{return resolve(path);}};

/** 🔭️ Names the first file at or above `directory` through which Cargo or rustup would reach a build started below it: an enclosing workspace manifest, a configuration other than Cargo's home one (Cargo reads that one wherever it runs), or a toolchain file; `undefined` when none does.
 * @see https://doc.rust-lang.org/cargo/reference/config.html#hierarchical-structure
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html#root-package
 * @see https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file */
export function cargoAncestorFileV1(directory:string,environment:NodeJS.ProcessEnv=process.env):string|undefined{
 const home=canonical(environment.CARGO_HOME||join(homedir(),".cargo"));
 for(let current=canonical(directory);;current=dirname(current)){
  for(const row of scratch.ancestorFiles){const path=join(current,row.path);if(existsSync(path)&&!(row.kind==="configuration"&&canonical(dirname(path))===home))return path;}
  if(dirname(current)===current)return undefined;
 }
}

/** 🏖️ The default places for scratch Cargo workspaces, in order: the test artifact directory, the temporary directory and, last, a system-wide temporary directory (`/var/tmp`, on Windows `%ProgramData%\semio-test-scratch`) that neither a checkout nor the home of the user encloses, for a test runner that puts the first two inside a checkout. */
export function cargoScratchCandidatesV1(environment:NodeJS.ProcessEnv=process.env,temporary:string=tmpdir(),system:string=process.platform==="win32"?join(process.env.ProgramData??"C:\\ProgramData","semio-test-scratch"):"/var/tmp"):readonly (string|undefined)[]{return [environment.SEMIO_TEST_ARTIFACT_DIR,temporary,system];}

/** 🏖️ Returns the directory a test creates its scratch Cargo workspaces in: the first candidate (by default the test artifact directory, the temporary directory, then a directory of the user home) that nothing above reaches Cargo from, so a run whose artifact directory lies inside a checkout never builds with that checkout's wrapper, compiler, target directory, workspace or toolchain; refuses when every candidate is reached, naming the files. */
export function cargoScratchBaseV1(candidates:readonly (string|undefined)[]=cargoScratchCandidatesV1(),environment:NodeJS.ProcessEnv=process.env):string{
 const reached:string[]=[];
 for(const candidate of candidates){if(!candidate?.trim())continue;const directory=resolve(candidate);mkdirSync(directory,{recursive:true});const file=cargoAncestorFileV1(directory,environment);if(file===undefined)return directory;reached.push(file);}
 throw Error("Scratch Cargo workspace outside every enclosing Cargo configuration, workspace and toolchain file required; reached through: "+reached.join(", "));
}

/** 🏖️ A fresh directory below the scratch base that this process removes when it exits (the system fallback has no runner that cleans it), for the tests that build below it. A workspace outside every checkout has no toolchain file, so the session also names the toolchain the repository pins (`RUSTUP_TOOLCHAIN`, unless the caller chose one) and every Cargo child of the test uses the same Cargo as the repository. */
export function cargoScratchSessionV1(candidates?:readonly (string|undefined)[],environment?:NodeJS.ProcessEnv):string{
 process.env.RUSTUP_TOOLCHAIN??=/^\s*channel\s*=\s*"([^"]+)"/mu.exec(readFileSync(resolve(import.meta.dir,"../../../../../../../../../../rust-toolchain.toml"),"utf8"))![1]!;
 const session=mkdtempSync(join(cargoScratchBaseV1(candidates,environment),"session-"));
 const remove=():void=>{if(process.env.SEMIO_TEST_KEEP_SCRATCH!=="1")try{rmSync(session,{recursive:true,force:true});}catch{}};
 process.on("exit",remove);process.on("beforeExit",remove);try{afterAll(remove);}catch{}
 return session;
}
