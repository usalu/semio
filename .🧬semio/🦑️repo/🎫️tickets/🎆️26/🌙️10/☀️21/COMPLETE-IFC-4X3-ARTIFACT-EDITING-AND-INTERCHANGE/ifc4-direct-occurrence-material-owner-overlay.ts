/** 🏢 Ticket-only direct IFC4 occurrence material owner. */
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
import sharedPlan from "./ifc4-shared-type-material-plan.json";
import {sharedMaterialUpdates} from "./ifc4-shared-type-material-ui.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"),owner=resolve(root,"name-owner.ts"),proof=resolve(root,"occurrence-material-proof.ts");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("occurrence material owner anchor "+a);return s.replace(a,()=>b)};
export function directOccurrenceOwnerUpdates(){
 const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex"),installed=sharedPlan.every(pin=>{const file=resolve(process.cwd(),pin.file);return existsSync(file)&&hash(readFileSync(file))===pin.after});const updates=installed?new Map(sharedPlan.map(pin=>{const file=resolve(process.cwd(),pin.file);return[file,readFileSync(file,"utf8")] as [string,string]})):sharedMaterialUpdates();let name=updates.get(owner)!;
 name=one(name,'import {inspectInheritedTypeMaterial} from "./inherited-material-proof.ts";','import {inspectInheritedTypeMaterial} from "./inherited-material-proof.ts";\nimport {inspectOccurrenceMaterial} from "./occurrence-material-proof.ts";');
 const method=` async inspectOccurrenceMaterial(revision:string,occurrence:bigint,requestId:string,control:PrivateLabelControl){this.#check(revision);if(this.#source===undefined)throw Error("ifc.occurrence-material.source");const captured=this.#snapshot,proof=await inspectOccurrenceMaterial(captured,occurrence,revision,()=>this.revision,control);this.#check(revision);if(captured!==this.#snapshot)throw Error("ifc.occurrence-material.stale");return{kind:"occurrence-material" as const,revision,requestId,...proof};}
`;
 name=one(name,' async inspectInheritedTypeMaterial(',method+' async inspectInheritedTypeMaterial(');
 updates.set(owner,name);updates.set(proof,readFileSync(resolve(import.meta.dirname,"ifc4-direct-occurrence-material-proof.ts"),"utf8"));return updates;
}
export function register(){const updates=directOccurrenceOwnerUpdates();plugin({name:"direct-occurrence-material-owner",setup(build){build.onResolve({filter:/occurrence-material-proof[.]ts$/},args=>({path:resolve(args.resolveDir??dirname(args.importer),args.path)}));for(const [path,source] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents:source,loader:"ts",resolveDir:dirname(path)}))}}})}
