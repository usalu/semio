from pathlib import Path
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land')
g=base/'🔬️gates/🟦️.ts'
s=g.read_text()
a=s.index('const spawnWait='); b=s.index('const isScript=',a)
chunk=s[a:b].replace('const spawnWait=', 'export const landSpawnWaitV1=').replace('spawnWait(', 'landSpawnWaitV1(').replace('LandGatePortsV1','LandOverlayPortsV1')
p=s.index('/** ⏳️ Sleeps for'); q=s.index('/** 🚦️ Runs the checks',p)
pause=s[p:q]
s=s[:a]+s[b:p]+s[q:]
s=s.replace('import {spawn} from "node:child_process";\n','').replace('import {constants,copyFileSync,cpSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";', 'import {existsSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,statSync} from "node:fs";').replace('import {dirname,isAbsolute,join,normalize,relative,resolve} from "node:path";', 'import {dirname,join,normalize,resolve} from "node:path";')
s=s.replace('import {landCopyInputsV1} from "../📥️inputs/🟦️.ts";\n','').replace('import {writeLandCheckoutRecordV1} from "../🏷️checkout/🟦️.ts";\n','')
s='import {landPauseV1,landSpawnWaitV1} from "../🪟️overlay/🟦️.ts";\n'+s.replace('spawnWait(', 'landSpawnWaitV1(')
g.write_text(s)
o=base/'🪟️overlay/🟦️.ts';o.parent.mkdir(exist_ok=True)
o.write_text('''import {spawn} from "node:child_process";
import {constants,copyFileSync,cpSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,statSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,isAbsolute,join,relative,resolve} from "node:path";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landCopyInputsV1} from "../📥️inputs/🟦️.ts";
import {writeLandCheckoutRecordV1} from "../🏷️checkout/🟦️.ts";
import {refuseLandV1} from "../📖️texts/🟦️.ts";

/** 🔌️ The dependencies of overlay creation and cleanup. */
export type LandOverlayPortsV1=Readonly<{clone?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;remove?:(path:string)=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal}>;

'''+chunk+pause)
for path in [base/'👷️remote-worker/🟦️.ts',base/'🏷️checkout/🧪️tests/🟦️.ts',base/'📥️inputs/🧪️tests/🟦️.ts',base/'🧪️tests/🧬️staged-schema/🟦️.ts']:
 t=path.read_text().replace('🔬️gates/🟦️.ts','🪟️overlay/🟦️.ts');path.write_text(t)
f=base/'🧭️flow/🟦️.ts';t=f.read_text().replace('import {landBuildOverlayV1,landOverlayRootV1,landRemoveOverlayV1,landPauseV1,landRunGatesV1', 'import {landBuildOverlayV1,landOverlayRootV1,landRemoveOverlayV1,landPauseV1} from "../🪟️overlay/🟦️.ts";\nimport {landRunGatesV1');f.write_text(t)
f=base/'🛰️remote/🟦️.ts';t=f.read_text().replace('import {landPauseV1,landTestRowsV1','import {landPauseV1} from "../🪟️overlay/🟦️.ts";\nimport {landTestRowsV1');f.write_text(t)
f=base/'🧪️tests/🟦️.ts';t=f.read_text().replace('import {landBuildOverlayV1,landBindDependenciesV1,landBindNestedDependenciesV1,landManifestFoldersV1,landMirrorDirectoriesV1,landFailedTestNamesV1','import {landBuildOverlayV1,landBindDependenciesV1,landBindNestedDependenciesV1,landManifestFoldersV1,landMirrorDirectoriesV1} from "../🪟️overlay/🟦️.ts";\nimport {landFailedTestNamesV1').replace('import {landRemoveOverlayV1} from "../🔬️gates/🟦️.ts"','import {landRemoveOverlayV1} from "../🪟️overlay/🟦️.ts"').replace('await import("../🔬️gates/🟦️.ts")','await import("../🪟️overlay/🟦️.ts")');f.write_text(t)
