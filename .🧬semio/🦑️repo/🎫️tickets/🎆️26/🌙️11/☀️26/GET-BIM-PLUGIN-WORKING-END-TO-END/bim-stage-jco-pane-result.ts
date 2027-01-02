import {mkdir,readFile,writeFile,access} from "node:fs/promises";
import {join,dirname} from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),base=join(generated,"schedule-outline-disabled-render-wire"),proof=join(generated,"bim-pane-render-proof-stage"),out=join(generated,"bim-jco-pane-result-stage");
const sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex");
const bytes=await readFile(join(base,"review.json")),proofBytes=await readFile(join(proof,"review.json"));
if(sha(bytes)!=="c311f1f3cc36f8e0a2caf6bf81355663fe2138389c483f638195e045347e2f14"||sha(proofBytes)!=="fefd473b488ca2385c08f4198882b92eb1f94ec701dd75f47729ac31aa75f575")throw Error("review changed");
const native=JSON.parse(await readFile(join(generated,"bim-candidate-source-1625.json"),"utf8"));
const sourcePath="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
const helperPath=join(dirname(sourcePath),"pane-render-outcome.ts");
const review=JSON.parse(bytes.toString());if(review.changes.some((r:{path:string})=>r.path===sourcePath||r.path===helperPath))throw Error("base path changed");
const original=await readFile(join(native.root,sourcePath),"utf8");if(sha(original)!=="47576d22862d5884ff1584069e8b29500a0bf19be94368319e3df28b7e534233")throw Error("component bridge changed");
try{await access(join(native.root,helperPath));throw Error("helper path exists")}catch(e){if((e as NodeJS.ErrnoException).code!=="ENOENT")throw e}
const p=JSON.parse(proofBytes.toString()).changes.find((r:{path:string})=>r.path.endsWith("/📜️reactor.wit"));
if(!p)throw Error("WIT proof missing");
const wit=await readFile(join(proof,p.after),"utf8");if(sha(wit)!==p.after||!wit.includes("pane-render-outcome: option<pane-render-outcome>"))throw Error("WIT slot changed");
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("source anchor changed");return s.replace(a,b)};
let bridge=replace(original,'import { originalOperationWorkerSource }','import { normalizePaneRenderOutcomeV1 } from "./pane-render-outcome.ts";\nimport { originalOperationWorkerSource }');
bridge=replace(bridge,'const validateActorUiPatchPairing = ${validateActorUiPatchPairing.toString()};','const validateActorUiPatchPairing = ${validateActorUiPatchPairing.toString()};\nconst normalizePaneRenderOutcomeV1 = ${normalizePaneRenderOutcomeV1.toString()};');
bridge=replace(bridge,'return { ...result, nextWake: optionValue(result.nextWake) ?? null, lifecycleReceipt: lifecycleReceipt(result.lifecycleReceipt, activationGeneration), uiPatchReceipt: uiPatchReceipt(result, activationGeneration), commandIngress: normalizeCommandIngress(result.commandIngress) };','return { ...result, nextWake: optionValue(result.nextWake) ?? null, lifecycleReceipt: lifecycleReceipt(result.lifecycleReceipt, activationGeneration), uiPatchReceipt: uiPatchReceipt(result, activationGeneration), paneRenderOutcome: normalizePaneRenderOutcomeV1(result.paneRenderOutcome, activationGeneration, encodeActorUiPatchReceipt), commandIngress: normalizeCommandIngress(result.commandIngress) };');
const helper=await readFile(join(import.meta.dirname,"bim-jco-pane-result.ts"),"utf8");
for(const s of [bridge,helper])new Bun.Transpiler({loader:"ts"}).transformSync(s);
await mkdir(out,{recursive:true});
const changes=[];
for(const [path,before,source] of [[sourcePath,sha(original),bridge],[helperPath,null,helper]] as const){const after=sha(source);await writeFile(join(out,after),source);changes.push({path,before,after,source:"object",stage:"host"})}
const manifest=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),proofReviewSha256:sha(proofBytes),changes},null,2)+"\n";
await writeFile(join(out,"review.json"),manifest);console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
