/** 🛁 Add read-only inherited material discovery to the IFC4 owner. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"),owner=resolve(root,"name-owner.ts"),proof=resolve(root,"inherited-material-proof.ts");
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("inherited material anchor "+a);return s.replace(a,()=>b)};
export function inheritedMaterialOwnerSource(s:string){
 s=one(s,'import {inspectTypeMaterial,proveTypeMaterial,type TypeMaterialAddress} from "./type-material-proof.ts";','import {inspectTypeMaterial,proveTypeMaterial,type TypeMaterialAddress} from "./type-material-proof.ts";\nimport {inspectInheritedTypeMaterial} from "./inherited-material-proof.ts";');
 const method=` async inspectInheritedTypeMaterial(revision:string,occurrence:bigint,requestId:string,control:PrivateLabelControl){this.#check(revision);if(this.#source===undefined)throw Error("ifc.inherited-material.source");const captured=this.#snapshot,proof=await inspectInheritedTypeMaterial(captured,occurrence,revision,()=>this.revision,control);this.#check(revision);if(captured!==this.#snapshot)throw Error("ifc.inherited-material.stale");return{kind:"inherited-material" as const,revision,requestId,...proof};}
`;
 return one(s,' async inspectPrivateTypeMaterial(',method+' async inspectPrivateTypeMaterial(');
}
export function inheritedOwnerUpdates(){return new Map([[owner,inheritedMaterialOwnerSource(readFileSync(owner,"utf8"))],[proof,readFileSync(resolve(import.meta.dirname,"ifc4-inherited-material-proof.ts"),"utf8")]])}
export function register(){const updates=inheritedOwnerUpdates();plugin({name:"inherited-material-owner",setup(build){build.onResolve({filter:/inherited-material-proof[.]ts$/},args=>({path:resolve(args.resolveDir??dirname(args.importer),args.path)}));for(const [path,source] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents:source,loader:"ts",resolveDir:dirname(path)}))}}})}
