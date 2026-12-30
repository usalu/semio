import {existsSync} from "node:fs";import {dirname,resolve} from "node:path";import type {BunPlugin} from "bun";
import {closeSync,openSync,unlinkSync} from "node:fs";
/** 🔐️ An overlay runs only where no write below live is possible (`no-write-to-live.sh`, ticket FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS): twice on 30 December 2026 a test copy changed live files through a link. The lock is tried, not believed. */
{const probe=`/Users/ueli/Documents/semio/.cache/f/overlay-lock-probe-${process.pid}`;let open=false;try{closeSync(openSync(probe,"wx"));open=true;unlinkSync(probe);}catch{}if(open)throw Error("Start this under no-write-to-live.sh: live can be written from here / Starte das unter no-write-to-live.sh: live ist von hier aus beschreibbar");}
/** 🧊️ A translated live file that names stage paths must never reach Bun's shared translation cache: later runs find it there by content and load the stage instead of live (30 December 2026). The cache is chosen before any script runs, so the overlay can only refuse. */
if(process.env.BUN_RUNTIME_TRANSPILER_CACHE_PATH!=="0")throw Error("Start bun with BUN_RUNTIME_TRANSPILER_CACHE_PATH=0: a stage laid over live must not write into the shared translation cache / Starte bun mit BUN_RUNTIME_TRANSPILER_CACHE_PATH=0: eine über live gelegte Stage darf nicht in den gemeinsamen Übersetzungs-Cache schreiben");
const LIVE="/Users/ueli/Documents/semio/",STAGE=process.env.STAGE!.replace(/\/?$/u,"/tree/");
export const used=new Set<string>();
export const overlay:BunPlugin={name:"overlay",setup(build){
 build.onResolve({filter:/^\.{1,2}\//u},args=>{const path=resolve(dirname(args.importer.replace(STAGE,LIVE)),args.path);if(!path.startsWith(LIVE))return undefined;const staged=STAGE+path.slice(LIVE.length);if(existsSync(staged)){used.add(path.slice(LIVE.length));return{path:staged};}return existsSync(path)?{path}:undefined;});
}};
