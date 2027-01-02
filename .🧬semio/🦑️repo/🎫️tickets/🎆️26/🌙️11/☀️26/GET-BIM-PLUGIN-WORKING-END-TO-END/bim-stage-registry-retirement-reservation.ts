import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
const g=join(import.meta.dirname,"🗑️generated"),stage=join(g,"bim-registry-retirement-reservation-stage"),input=join(g,"bim-document-service-availability-stage"),hash=(x:string|Uint8Array)=>Bun.SHA256.hash(x,"hex");
const prior=readFileSync(join(input,"review.json"));if(hash(prior)!=="5eb3cdd308c9c899a80c02b69a35d7546f169a08ed69e499e2c897a650988186")throw Error("parent");
const row=JSON.parse(prior.toString()).changes[0];let body=readFileSync(join(input,row.after),"utf8");if(hash(body)!==row.after)throw Error("object");
function replace(a:string,b:string){if(body.split(a).length!==2)throw Error("anchor "+a);body=body.replace(a,b)}
replace("  private revision = 0n;","  private revision = 0n;\n  private retirement: object | null = null;");
replace("  install(driver: InstalledServiceDriverV1<Context>): () => void {","  install(driver: InstalledServiceDriverV1<Context>): () => void {\n    if (this.retirement !== null) throw new Error(\"installed-service.retirement-reserved\");");
replace('return () => { if (this.drivers.get(key) !== driver) return;','return () => { if (this.retirement !== null) throw new Error("installed-service.retirement-reserved"); if (this.drivers.get(key) !== driver) return;');
replace('  /** 🔎️ Checks exact cleanup capability',`  /** 🧷 Retains one exact installed producer while replacement remains private. */
  reserveDocumentRetirement(context: Context, stillCurrent: () => boolean): {valid(): boolean; abort(): boolean} | undefined {
    if (this.retirement !== null) return undefined;
    const token = {}; this.retirement = token;
    const clear = () => { if (this.retirement === token) this.retirement = null; };
    let release: (() => boolean) | undefined; let called=false;
    try {
      if (!stillCurrent() || this.retirement !== token || this.drivers.size !== 1) { clear(); return undefined; }
      const revision=this.revision, [key,driver]=this.drivers.entries().next().value!;
      const data=(v:object,k:string):unknown=>{const d=Object.getOwnPropertyDescriptor(v,k);return d&&Object.hasOwn(d,"value")?d.value:undefined};
      const method=data(driver,"reserveDocumentRetirement");
      if (typeof method !== "function") { clear(); return undefined; }
      called=true; const handle=(method as (context:Context,stillCurrent:()=>boolean)=>unknown).call(driver,context,stillCurrent);
      if (handle === undefined) { clear(); return undefined; }
      if (typeof handle !== "object" || handle === null) return undefined;
      const observe=data(handle,"observe"), abort=data(handle,"abort");
      if (typeof observe !== "function" || typeof abort !== "function") return undefined;
      release=()=>{try{return abort.call(handle)===true}catch{return false}};
      const valid=()=>{try{return this.retirement===token&&this.revision===revision&&this.drivers.get(key)===driver&&data(driver,"reserveDocumentRetirement")===method&&stillCurrent()&&this.retirement===token&&this.revision===revision&&this.drivers.get(key)===driver&&["waiting","observed-retired"].includes(observe.call(handle))&&data(handle,"observe")===observe&&data(handle,"abort")===abort&&stillCurrent()&&this.retirement===token&&this.revision===revision&&this.drivers.get(key)===driver&&data(driver,"reserveDocumentRetirement")===method}catch{return false}};
      if (!valid()) { if (release()) clear(); return undefined; }
      return {valid, abort:()=>{if(this.retirement!==token)return false;if(!release!())return false;clear();return true}};
    } catch { if ((!called && !release) || (release && release())) clear(); return undefined; }
  }

  /** 🔎️ Checks exact cleanup capability`);
mkdirSync(stage,{recursive:true});const after=hash(body);writeFileSync(join(stage,after),body);
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes:[{path:row.path,before:row.after,after,source:"object"}]},null,2)+"\n";
writeFileSync(join(stage,"review.json"),review);console.log(JSON.stringify({parent:hash(prior),review:hash(review),after}));
