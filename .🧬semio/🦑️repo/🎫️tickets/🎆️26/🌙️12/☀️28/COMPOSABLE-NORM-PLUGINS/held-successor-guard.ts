import assert from "node:assert/strict";
import {resolve} from "node:path";

export const successorPredecessorId="20261229T180842574Z-87601-796oj1";
export const successorPredecessorCapture="release-after-20261229T170354567Z-14851-w3z6v1.json";

/** 🛂️ Admits only the observed held compiler failure and its exact six-package release invocation. */
export function requireHeldSuccessorV1(run:any,capture:any,captureMtime:number,output:string,expected:readonly string[]):void{
 assert.equal(run.id,successorPredecessorId);assert.equal(run.pid,87601);assert.equal(run.state,"failed");assert.equal(run.exitCode,1);
 assert(run.command.includes("watch-held-release.ts --after-compile-failure --refresh-path-lock --after-held"));
 assert(captureMtime>=run.startedAtMs);assert.equal(capture.schema,"semio.cargo.capture/v1");assert.equal(capture.version,1);
 assert.deepEqual(capture.exit,{capacity:"none",signal:null,status:101});
 const args=capture.command as string[];assert(Array.isArray(args));assert.equal(args[0],"build");
 const values=(flag:string)=>args.flatMap((word,i)=>word===flag?[args[i+1]]:[]);
 assert.deepEqual(values("--target"),["wasm32-wasip2"]);assert.deepEqual(values("--profile"),["release"]);
 assert.deepEqual(values("--manifest-path"),["🌎️hub/Cargo.toml"]);assert.equal(args.filter(x=>x==="--keep-going").length,1);
 assert.equal(expected.length,6);assert.equal(new Set(expected).size,6);assert.deepEqual(values("-p").toSorted(),[...expected].toSorted());
 const errors=output.split(/\r?\n/u).filter(line=>/^error(?:\[|:)/u.test(line));
 if (errors.at(-1) === `error: Held release retry exited ${capture.exit.status}`) errors.pop();
 assert.deepEqual(errors,[
  "error[E0433]: cannot find `ScopedTransitionRowComparison` in `causal`",
  "error[E0425]: cannot find type `ScopedTransitionRowComparison` in module `semio_os_spr::causal`",
  "error: could not compile `semio-os-store-engine-derived` (lib) due to 2 previous errors; 16 warnings emitted",
 ],"Unexpected, duplicated or additional compiler failures");
}

export const lockedPredecessorId="20261229T193836871Z-5050-ughfw5";
export const lockedPredecessorCommand="repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/COMPOSABLE-NORM-PLUGINS/watch-held-release.ts --after-compile-failure --after-current-held-failure";
export const lockedPackages=["semio-hub-norm-energy-component","semio-hub-norm-product-data-component","semio-hub-norm-eurocode-component","semio-hub-norm-eurocode-ground-component","semio-hub-norm-eurocode-structural-component","semio-hub-norm-eurocode-materials-component"] as const;

/** 🔒️ Admits only the exact cold locked refusal before any compiler work. */
export function requireLockedRefusalV1(run:any,capture:any,captureMtime:number,output:string,original:readonly string[],root:string):void{
 assert.equal(run.id,lockedPredecessorId);assert.equal(run.pid,5050);assert.equal(run.state,"failed");assert.equal(run.exitCode,1);assert.equal(run.command,lockedPredecessorCommand);
 assert(Number.isFinite(run.startedAtMs)&&Number.isFinite(run.finishedAtMs)&&captureMtime>=run.startedAtMs&&captureMtime<=run.finishedAtMs,"Capture must belong to terminal run");
 const refusal=`error: cannot update the lock file ${resolve(root,"🌎️hub/Cargo.lock")} because --locked was passed to prevent this`;
 assert.deepEqual(run.firstFailure,{kind:"bun-test",line:refusal});
 assert.equal(capture.schema,"semio.cargo.capture/v1");assert.equal(capture.version,1);assert.equal(capture.sourceRoot,root);assert.deepEqual(capture.exit,{capacity:"none",signal:null,status:101});
 assert.equal(capture.graph,null);assert.equal(capture.observation,null);assert.equal(capture.receipt,null);assert.deepEqual(capture.diagnostics,{errors:0,refusedUnits:0,rows:[],truncated:false,warnings:0});
 const split=original.indexOf("--");assert(split>0);const args=original.slice(split+1);assert.equal(args[0],"build");assert.equal(args.filter(x=>x==="--locked").length,1);assert.equal(args.filter(x=>x==="--keep-going").length,1);
 const values=(flag:string)=>args.flatMap((word,i)=>word===flag?[args[i+1]]:[]);
 assert.deepEqual(values("-p").toSorted(),[...lockedPackages].toSorted());assert.deepEqual(values("--manifest-path"),["🌎️hub/Cargo.toml"]);assert.deepEqual(values("--target"),["wasm32-wasip2"]);
 assert.deepEqual(original.slice(0,4),["cargo","--store=shared","--configuration=release","--parallelism=1"]);
 const prefix=["build","-j","1",...args.slice(1),"--profile","release"];assert(Array.isArray(capture.command));assert.deepEqual(capture.command.slice(0,prefix.length),prefix);assert(capture.command.slice(prefix.length).every((x:unknown)=>typeof x==="string"&&x.startsWith("--config=profile.release.")));
 assert.deepEqual(output.split(/\r?\n/u).filter(line=>/^\s*error(?:\[|:)/u.test(line)).map(line=>line.trim()),[refusal,"error: Held release retry exited 101"]);
 assert(!/^\s*(?:Compiling|Checking|Finished)\s/mu.test(output)&&!output.includes('"reason":"compiler-message"'),"Compiler activity is not a cold refusal");
}

/** 🧰️ Selects the path-only preparation retry while retaining every other build argument. */
export function lockedRefusalRetryArgsV1(original:readonly string[],originalCapture:string,nextCapture:string):string[]{
 assert.notEqual(resolve(originalCapture),resolve(nextCapture));
 const args=[...original],capture=args.findIndex(arg=>arg.startsWith("--capture="));
 assert(capture>0&&args.filter(arg=>arg.startsWith("--capture=")).length===1);assert.equal(resolve(args[capture]!.slice("--capture=".length)),resolve(originalCapture));
 const lock=args.indexOf("--locked");assert(lock>args.indexOf("--")&&lock===args.lastIndexOf("--locked"));
 args[capture]="--capture="+nextCapture;args.splice(capture,0,"--hold");args.splice(args.indexOf("--locked"),1);return args;
}
