import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),stage=join(g,"bim-worker-replacement-folder-ready-custody-stage"),input=join(g,"bim-worker-replacement-retirement-custody-stage"),hash=(x:string|Uint8Array)=>Bun.SHA256.hash(x,"hex");
const prior=readFileSync(join(input,"review.json"));if(hash(prior)!=="49100ff4d0cbbe0acb7fd67664b3f0873128f7f670ffc919d681d3b42b752616")throw Error("parent");
const row=JSON.parse(prior.toString()).changes[0];let body=readFileSync(join(input,row.after),"utf8");if(hash(body)!==row.after)throw Error("object");
function replace(a:string,b:string){if(body.split(a).length!==2)throw Error("anchor "+a);body=body.replace(a,b)}
replace("type Candidate={state:", "type Candidate={ready:Promise<boolean>;state:");
replace("openClientInstanceId:string;closed:boolean}>","openClientInstanceId:string;closed:boolean;docAbort:AbortController}>");
replace('receipt.status==="ready"&&ports.current(owner,identity,address)','receipt.status==="ready"&&!candidate.state.closed&&!candidate.state.docAbort.signal.aborted&&candidate.state.runtimeKey===identity.runtimeKey&&candidate.state.openClientInstanceId===identity.candidateClientId&&ports.current(owner,identity,address)');
replace("&&!candidate.state.closed&&candidate.state.runtimeKey", "&&!candidate.state.closed&&!candidate.state.docAbort.signal.aborted&&candidate.state.runtimeKey");
replace("retirement:Retirement;ready:boolean;notify:", "retirement:Retirement;ready:boolean;folderReady:boolean;posted:boolean;notify:");
replace('held.ready=true;try{ports.post(identity,"prepared")}', 'held.ready=true;if(!held.folderReady||held.posted)return;if(candidate.state.closed||candidate.state.docAbort.signal.aborted||candidate.state.runtimeKey!==identity.runtimeKey||candidate.state.openClientInstanceId!==identity.candidateClientId||!ports.current(owner,identity,address)||ports.client(owner)!==identity.previousClientId||pending.get(identity.runtimeKey)!==held){notify({status:"stale"});ports.close.cancelPrivate(address,notify,owner);return}held.posted=true;try{ports.post(identity,"prepared")}');
replace("held={identity,address,owner,candidate,retirement,ready:false,notify};","held={identity,address,owner,candidate,retirement,ready:false,folderReady:false,posted:false,notify};");
replace('  return true;\n }\n function abort(identity:Identity):boolean {',`  if(pending.get(identity.runtimeKey)===held){
   const failed=()=>{
    if(pending.get(identity.runtimeKey)!==held)return;
    pending.delete(identity.runtimeKey);held.cancelExpiry?.();ports.custody.discard(identity);dispose();release();ports.close.cancelPrivate(address,notify,owner);
    try{ports.post(identity,"rejected")}catch{}
   };
   void candidate.ready.then(ready=>{if(pending.get(identity.runtimeKey)!==held)return;if(ready!==true){failed();return}held.folderReady=true;if(held.ready)notify({status:"ready"})},failed);
  }
  return true;
 }
 function abort(identity:Identity):boolean {`);
replace("&&held.ready&&held.retirement.valid()", "&&held.ready&&held.folderReady&&held.posted&&held.retirement.valid()");
mkdirSync(stage,{recursive:true});const after=hash(body);writeFileSync(join(stage,after),body);
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes:[{path:row.path,before:row.after,after,source:"object"}]},null,2)+"\n";
writeFileSync(join(stage,"review.json"),review);console.log(JSON.stringify({parent:hash(prior),review:hash(review),after}));
