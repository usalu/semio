/** 🛰️ H199: runs test files (or the type check) on idle fleet workers only, through the fleet gate port of `repo land` with the staged files as overlay (no stage: the live files), so the staged files sit at their real paths; never runs anything here and answers `unavailable` when no worker is free. usage (cwd = checkout): bun fleet-gate.ts <stage-dir|none> <tests|typecheck> <out.json> <path>... (a single `-` stands for every written .ts file of the stage) */
import {mkdirSync,realpathSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
const root=realpathSync(process.cwd()),[stage,kind,out,...paths]=process.argv.slice(2);
if(stage===undefined||kind===undefined||out===undefined||paths.length===0){console.error("usage: bun fleet-gate.ts <stage-dir|none> <tests|typecheck> <out.json> <path>...");process.exit(2);}
const land="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land";
const live=await import(join(root,land,"🟦️.ts")),remote=await import(join(root,land,"🛰️remote/🟦️.ts"));
const changeset=live.landChangesetV1(resolve(stage==="none"?"/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H228/baseline":stage));
const limits=live.readLandPolicyV1(),narrowed={...limits,gates:{...limits.gates,remote:{...limits.gates.remote,parallel:2}}};
const port=remote.landRemoteFleetV1(root,{...process.env,SEMIO_WORKSPACE_ROOT:root},{},narrowed);
const scripts=paths[0]==="-"?changeset.entries.filter((entry:{op:string;path:string})=>entry.op==="write"&&entry.path.endsWith(".ts")).map((entry:{path:string})=>entry.path):paths;
const outcome=await port({gate:{kind:kind as "tests"|"typecheck",paths:scripts},changeset,language:"en"});
writeFileSync(out,JSON.stringify(outcome,null,1));
console.log(outcome.kind==="verdict"?(outcome.passed?"passed":"failed")+" on "+outcome.worker:"unavailable: "+outcome.reason);
process.exit(outcome.kind==="verdict"&&outcome.passed?0:outcome.kind==="verdict"?1:3);
