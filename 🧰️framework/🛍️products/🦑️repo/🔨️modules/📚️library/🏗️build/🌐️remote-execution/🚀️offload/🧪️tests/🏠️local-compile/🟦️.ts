import {spawnSync,type SpawnSyncReturns} from "node:child_process";
import {mkdirSync} from "node:fs";
import {join,resolve} from "node:path";
import {parseRustcUnitV1} from "../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {workerRustSourceRemapV1} from "../../🧰️toolchain/🟦️.ts";
import {debugMapArgumentsV1,linkRootArgumentsV1,neutralFrameV1} from "../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🟦️.ts";

/** 🏠️ Compiles a unit as the unit cache wrapper does on the requesting machine: with the remap of the toolchain sources, its link root and debug map arguments, in the neutral directory where the recorded names are relative.
 * @see ../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts */
export function compileLocallyV1(input:Readonly<{rustc:string;args:readonly string[];cwd:string;neutral:string;environment:NodeJS.ProcessEnv}>):SpawnSyncReturns<string>{
 const {rustc,args,cwd,neutral,environment}=input,unit=parseRustcUnitV1(args),full=[...args,...workerRustSourceRemapV1(rustc,args,environment),...linkRootArgumentsV1(args,resolve(cwd,unit.outDir)),...debugMapArgumentsV1(args)],directory=join(neutral,"n"),placed=neutralFrameV1({args:full,cwd,source:unit.source,directory});
 mkdirSync(directory,{recursive:true});
 return spawnSync(rustc,[...placed?.args??full],{cwd:placed?.cwd??cwd,encoding:"utf8",env:environment});
}
