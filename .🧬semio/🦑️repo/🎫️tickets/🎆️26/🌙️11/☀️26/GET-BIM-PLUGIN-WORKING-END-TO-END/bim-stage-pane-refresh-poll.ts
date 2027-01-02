import {mkdir,readFile,writeFile,access} from "node:fs/promises";
import {join,dirname} from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),base=join(generated,"schedule-outline-disabled-render-wire"),proof=join(generated,"bim-pane-render-proof-stage"),guest=join(generated,"bim-pane-poll-callgraph-stage"),out=join(generated,"bim-pane-refresh-poll-stage");
const sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex");
const bytes=await readFile(join(base,"review.json")),proofBytes=await readFile(join(proof,"review.json")),guestBytes=await readFile(join(guest,"review.json"));
if(sha(bytes)!=="c311f1f3cc36f8e0a2caf6bf81355663fe2138389c483f638195e045347e2f14"||sha(proofBytes)!=="fefd473b488ca2385c08f4198882b92eb1f94ec701dd75f47729ac31aa75f575"||sha(guestBytes)!=="e9df494c7758a50676a82e14603ac3ba3d04f14fd73a50eab1050d056cc7a9ea")throw Error("review changed");
const native=JSON.parse(await readFile(join(generated,"bim-candidate-source-1625.json"),"utf8"));
const sourcePath="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🛤️poll-lanes/🟦️.ts",helperPath=join(dirname(sourcePath),"pane-refresh.ts");
if(JSON.parse(bytes.toString()).changes.some((r:{path:string})=>r.path===sourcePath||r.path===helperPath))throw Error("base path changed");
const original=await readFile(join(native.root,sourcePath),"utf8");if(sha(original)!=="1778928efc5595d4ceab285cd8eab3611f2f99fdcf95df259edc8cbcb77df6d8")throw Error("poll lane changed");
try{await access(join(native.root,helperPath));throw Error("helper path exists")}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e}
const wit=JSON.parse(proofBytes.toString()).changes.find((r:{path:string})=>r.path.endsWith("/📜️pane-render-proof.wit"));
if(!wit)throw Error("proof request missing");
const proofText=await readFile(join(proof,wit.after),"utf8");if(sha(proofText)!==wit.after||!proofText.includes("refresh-id: u64"))throw Error("proof request changed");
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("source anchor changed");return s.replace(a,b)};
let lane='import { assertPaneRefreshPollAllowed } from "./pane-refresh.ts";\n'+original;
lane=replace(lane,'      if (events.length > 1) throw new Error("document browser actor: a reactor turn admits at most one event");','      if (events.length > 1) throw new Error("document browser actor: a reactor turn admits at most one event");\n      assertPaneRefreshPollAllowed(events);');
const helper=await readFile(join(import.meta.dirname,"bim-pane-refresh-poll.ts"),"utf8");
for(const s of [lane,helper])new Bun.Transpiler({loader:"ts"}).transformSync(s);
await mkdir(out,{recursive:true});const changes=[];
for(const [path,before,source] of [[helperPath,null,helper],[sourcePath,sha(original),lane]] as const){const after=sha(source);await writeFile(join(out,after),source);changes.push({path,before,after,source:"object",stage:"host"})}
const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),proofReviewSha256:sha(proofBytes),guestProbeSha256:sha(guestBytes),changes},null,2)+"\n";
await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
