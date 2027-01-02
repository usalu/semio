import {mkdir,readFile,writeFile,access} from "node:fs/promises";
import {join,dirname} from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),base=join(generated,"schedule-outline-disabled-pane-refresh-coordinator"),wit=join(generated,"bim-pane-poll-lifecycle-stage"),out=join(generated,"bim-pane-lifecycle-poll-port-stage");
const sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex");
const bytes=await readFile(join(base,"review.json")),witBytes=await readFile(join(wit,"review.json"));
if(sha(bytes)!=="8d777d8c1795d24e119f3f9d7c7e2f238da5fb1fc4dcec9eb75ef5a2222ec692"||sha(witBytes)!=="0f7917ed7de94a687ed649ce45fc966af820b97dda96459455f9711ba4dc0486")throw Error("review changed");
const native=JSON.parse(await readFile(join(generated,"bim-candidate-source-1625.json"),"utf8"));
const review=JSON.parse(bytes.toString()),row=review.changes.find((r:{path:string})=>r.path.endsWith("🛤️poll-lanes/🟦️.ts"));
if(!row)throw Error("poll lane missing");
const helperPath=join(dirname(row.path),"pane-lifecycle.ts");
if(review.changes.some((r:{path:string})=>r.path===helperPath))throw Error("helper already staged");
try{await access(join(native.root,helperPath));throw Error("helper exists")}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e}
const witRow=JSON.parse(witBytes.toString()).changes.find((r:{path:string})=>r.path.endsWith("/📜️pane-poll-lifecycle.wit"));
if(!witRow||witRow.after!=="01065df817082e403544e84b213178975be4d5016a733a4ec37dcd317ecfa83e")throw Error("WIT request changed");
const witSource=await readFile(join(wit,witRow.after),"utf8");if(sha(witSource)!==witRow.after||!witSource.includes("transition-sequence: u64"))throw Error("WIT object changed");
const original=await readFile(join(base,row.after),"utf8");if(sha(original)!==row.after)throw Error("poll lane object changed");
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("source anchor changed");return s.replace(a,b)};
let lane='import { assertPaneLifecyclePollAllowed } from "./pane-lifecycle.ts";\n'+original;
lane=replace(lane,"      assertPaneRefreshPollAllowed(events);","      assertPaneRefreshPollAllowed(events);\n      assertPaneLifecyclePollAllowed(events);");
const helper=await readFile(join(import.meta.dirname,"bim-pane-lifecycle-poll-port.ts"),"utf8");
for(const s of [lane,helper])new Bun.Transpiler({loader:"ts"}).transformSync(s);
await mkdir(out,{recursive:true});const changes=[];
for(const [path,before,source] of [[helperPath,null,helper],[row.path,row.after,lane]] as const){const after=sha(source);await writeFile(join(out,after),source);changes.push({path,before,after,source:"object",stage:"host"})}
const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),witReviewSha256:sha(witBytes),changes},null,2)+"\n";
await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
