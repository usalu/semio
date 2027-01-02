import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),stage=join(g,"bim-worker-cleared-frontier-stage"),input=join(g,"bim-worker-source-cleared-stage"),hash=(x:string|Uint8Array)=>Bun.SHA256.hash(x,"hex");
const prior=readFileSync(join(input,"review.json"));if(hash(prior)!=="a328282c2c2ae83d05b90993daaabb3f2950054c8831db57c198fac89b6c205f")throw Error("parent");
const rows=JSON.parse(prior.toString()).changes;function load(suffix:string){const row=rows.find((x:{path:string})=>x.path.endsWith(suffix));if(!row)throw Error(suffix);const body=readFileSync(join(input,row.after),"utf8");if(hash(body)!==row.after)throw Error("object");return {row,body}}
function replace(text:string,a:string,b:string){if(text.split(a).length!==2)throw Error("anchor "+a);return text.replace(a,b)}
const ledger=load("source-atomic-correlation.ts");let body=ledger.body;
body=replace(body,"type Group=Readonly<",`type Frontier=Readonly<{document_id:string;head_edit_ordinal:number;head_edit_id:string;last_commit_seq:number;chain_hash:readonly number[]}>;
function copyFrontier(value:Frontier,documentId:string):Frontier|null {
 if(!value||typeof value!=="object")return null;
 const {document_id,head_edit_ordinal,head_edit_id,last_commit_seq,chain_hash}=value;
 if(!Array.isArray(chain_hash)&&!(chain_hash instanceof Uint8Array))return null;
 const bytes=Array.from(chain_hash);
 if(typeof documentId!=="string"||!documentId||new TextEncoder().encode(documentId).length>256||document_id!==documentId||typeof head_edit_id!=="string"||new TextEncoder().encode(head_edit_id).length>128||!Number.isSafeInteger(head_edit_ordinal)||head_edit_ordinal<0||!Number.isSafeInteger(last_commit_seq)||last_commit_seq<0||bytes.length!==32||bytes.some(x=>!Number.isInteger(x)||x<0||x>255))return null;
 return Object.freeze({document_id,head_edit_ordinal,head_edit_id,last_commit_seq,chain_hash:Object.freeze(bytes)});
}
type Group=Readonly<`);
body=replace(body,"mutationIds:readonly string[]}>;","mutationIds:readonly string[];frontier:Frontier}>;");
body=replace(body,"#parts=0;#bytes=0;#frontier=0;","#parts=0;#bytes=0;#frontier=0;#cleared:Frontier|null=null;");
body=replace(body,"admit(owner:Owner,parts:readonly Uint8Array[],rows:readonly Row[]):Group|null {try{","admit(owner:Owner,parts:readonly Uint8Array[],rows:readonly Row[],frontier:Frontier,documentId:string):Group|null {try{\n  const snapshot=copyFrontier(frontier,documentId);if(!snapshot)return null;");
body=replace(body,"mutationIds:Object.freeze(ids)});","mutationIds:Object.freeze(ids),frontier:snapshot});");
body=replace(body,"this.#frontier=group.last;this.#groups.shift();return true","this.#frontier=group.last;this.#cleared=group.frontier;this.#groups.shift();return true");
body=replace(body," frontier():number{return this.#frontier}"," /** 🧾 Returns only a settled group frontier for the same live source owner. */\n clearedFrontier(owner:Owner):Frontier|null {try{return owner===this.#owner&&owner.current()?this.#cleared:null}catch{return null}}\n frontier():number{return this.#frontier}");
body=replace(body,"rows:readonly Row[]):Group|null {let ledger=","rows:readonly Row[],frontier:Frontier,documentId:string):Group|null {let ledger=");
body=replace(body,"return ledger.admit(owner,parts,rows)}","return ledger.admit(owner,parts,rows,frontier,documentId)}");
body += `\n/** 🔎 Reads only the last settled group frontier for the exact live source owner. */\nexport function observedClearedAtomicSourceFrontierV1(state:object,owner:Owner):Frontier|null {return owners.get(state)?.clearedFrontier(owner)??null}\n`;
const broker=load("📦️atomic-hub-group/🟦️.ts");let hub=replace(broker.body,"recordAtomicSourceGroupV1(state, source, sealed.parts, sealed.envelopes)","recordAtomicSourceGroupV1(state, source, sealed.parts, sealed.envelopes, frontier, state.config.documentId)");
mkdirSync(stage,{recursive:true});const changes=[];for(const [row,text] of [[ledger.row,body],[broker.row,hub]] as const){new Bun.Transpiler({loader:"ts"}).transformSync(text);const after=hash(text);writeFileSync(join(stage,after),text);changes.push({path:row.path,before:row.after,after,source:"object"})}
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes},null,2)+"\n";
writeFileSync(join(stage,"review.json"),review);console.log(JSON.stringify({parent:hash(prior),review:hash(review),changes}));
