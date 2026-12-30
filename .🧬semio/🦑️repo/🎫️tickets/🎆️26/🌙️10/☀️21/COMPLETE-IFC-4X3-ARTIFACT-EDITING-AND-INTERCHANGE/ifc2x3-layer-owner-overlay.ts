/** 🧱 Attach the independent IFC2X3 layer inspection to the edition owner. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),owner=resolve(root,"🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts"),proof=resolve(root,"🔎️details/✏️edit/layer_usage_2x3.ts");
const one=(source:string,anchor:string,replacement:string)=>{if(source.split(anchor).length!==2)throw Error("IFC2X3 layer anchor "+anchor);return source.replace(anchor,()=>replacement)};
export function layer2OwnerUpdates(){
 let source=readFileSync(owner,"utf8"),anchor='import {inspectPrivateMaterial,provePrivateMaterial} from "../../../../../../🔎️details/✏️edit/material_2x3.ts";';
 source=one(source,anchor,anchor+'\nimport {inspectLayerUsage} from "../../../../../../🔎️details/✏️edit/layer_usage_2x3.ts";');
 const method=' async inspectLayerUsage(revision:string,product:bigint,requestId:string,progress:(phase:string,work:number,limit:number)=>void){this.#check(revision);const captured=this.#snapshot,proof=await inspectLayerUsage(captured,{ifc2x3AttributeDeclarations,ifc2x3IsSubtype,ifc2x3SelectAccepts,ifc2x3EnumMembers},product,revision,()=>this.revision,new AbortController().signal,()=>hostContinuations.yieldContinuation(),progress.bind(null,"edition-layer-proof"));this.#check(revision);if(this.#snapshot!==captured)throw Error("ifc.layer2.stale");return{kind:"layer-usage" as const,revision,requestId,...proof};}\n';
 source=one(source,' async inspectPrivateMaterial(',method+' async inspectPrivateMaterial(');
 return new Map([[owner,source],[proof,readFileSync(resolve(import.meta.dirname,"ifc2x3-layer-proof.ts"),"utf8")]]);
}
export function register(){const updates=layer2OwnerUpdates();plugin({name:"layer2-owner",setup(builder){builder.onResolve({filter:/layer_usage_2x3[.]ts$/},args=>({path:resolve(args.resolveDir??dirname(args.importer),args.path)}));for(const [path,contents] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");builder.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
