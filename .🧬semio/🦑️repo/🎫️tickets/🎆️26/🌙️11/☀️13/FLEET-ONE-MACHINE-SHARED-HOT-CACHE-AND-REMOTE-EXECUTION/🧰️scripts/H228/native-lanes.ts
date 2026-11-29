/** 🚂️ H228: runs the native test files (a Rust integration test and a Go package test) through the fleet gate port with the staged runner as overlay, so each worker runs `repo test-file` of the overlay and the mapped command is a child of its admitted Script envelope. usage (cwd = checkout): bun native-lanes.ts <stage-dir> <test file>... */
import {mkdirSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
const root=realpathSync(process.cwd()),[stage,...files]=process.argv.slice(2);
if(stage===undefined||files.length===0){console.error("usage: bun native-lanes.ts <stage-dir> <test file>...");process.exit(2);}
const land="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land";
const live=await import(join(root,land,"🟦️.ts")),remote=await import(join(root,land,"🛰️remote/🟦️.ts"));
const changeset=live.landChangesetV1(resolve(stage));
const port=remote.landRemoteFleetV1(root,{...process.env,SEMIO_WORKSPACE_ROOT:root});
const outcome=await port({gate:{kind:"tests",paths:files},changeset,language:"en"});
console.log(JSON.stringify(outcome,null,1));
process.exit(outcome.kind==="verdict"&&outcome.passed?0:1);
