/** 📏️ Lists the stage-lock workspaces whose staged lock or atomic temporary exceeds the path budget. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync,realpathSync} from "node:fs";
import {join,posix,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const args=process.argv.slice(2);
if(args.length!==2)throw Error("usage: preflight-canonical-pdf-lock-paths.ts <managed-overlay> <ticket-stage>");
const root=realpathSync(process.cwd()),overlay=realpathSync(resolve(args[0]!)),stage=realpathSync(resolve(args[1]!));
if(overlay===root)throw Error("A managed stage overlay is required, not the live checkout");
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const load=(path:string)=>import(pathToFileURL(join(root,owner,path)).href);
const [{stageLockWorkspacesV1},{stageLockPlanV1},{landChangesetV1},{asynchronousLimitsInventoryV1},{limitsAllRootsV1}]=await Promise.all([
 load("🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts"),load("🚉️land/🎭️stage-run/🔒️lock/🟦️.ts"),load("🚉️land/🟦️.ts"),load("🚧️limits/📁️inventory/🟦️.ts"),load("🚧️limits/🟦️.ts")]);
const policy=JSON.parse(readFileSync(join(root,owner,"🚧️limits/🔣️.json"),"utf8"));
const snapshot=()=>{const entries=landChangesetV1(stage).entries;const hash=createHash("sha256").update(readFileSync(join(stage,"stage.json"))).update(JSON.stringify(entries)).digest("hex");return {entries,hash};};
const before=snapshot();
for(const entry of before.entries as readonly {path:string;op:string;after:string|null}[]){const path=join(overlay,...entry.path.split("/"));if(entry.op==="delete"){if(existsSync(path))throw Error(`Overlay retains staged deletion: ${entry.path}`);}else if(!existsSync(path)||createHash("sha256").update(readFileSync(path)).digest("hex")!==entry.after)throw Error(`Overlay differs from staged write: ${entry.path}`);}
const entries=before.entries.filter((row:{path:string})=>posix.basename(row.path)==="Cargo.toml"),changed=entries.map((row:{path:string})=>row.path),deleted=entries.filter((row:{op:string})=>row.op==="delete").map((row:{path:string})=>row.path);
const inventory=async(tree:string)=>(await asynchronousLimitsInventoryV1(tree,limitsAllRootsV1(tree),policy)).manifests;
const here=stageLockWorkspacesV1(overlay,await inventory(overlay),changed.filter((path:string)=>existsSync(join(overlay,path))));
const there=deleted.length?stageLockWorkspacesV1(root,await inventory(root)):new Map();
const plan=stageLockPlanV1(here,there,changed,deleted,(path:string)=>existsSync(join(overlay,path)));
const reserve=16,maximum=256;
const rows=plan.regenerate.map((workspace:string)=>{const lock=posix.join(workspace,"Cargo.lock"),staged=join(stage,"tree",...lock.split("/"));return {workspace,lock,stagedUtf16:staged.length,atomicReservedUtf16:staged.length+reserve,liveExists:existsSync(join(root,...lock.split("/")))};}).filter((row:{atomicReservedUtf16:number})=>row.atomicReservedUtf16>maximum);
if(snapshot().hash!==before.hash)throw Error("Stage changed while the lock plan was inspected");
process.stderr.write(`stage-lock preflight: ${plan.regenerate.length} regenerations, ${plan.remove.length} removals, ${rows.length} over the reserved path limit; stage ${before.hash}\n`);
process.stdout.write("PDF_LOCK_PATH_PREFLIGHT "+JSON.stringify(rows.map((row:{workspace:string})=>row.workspace))+"\n");
