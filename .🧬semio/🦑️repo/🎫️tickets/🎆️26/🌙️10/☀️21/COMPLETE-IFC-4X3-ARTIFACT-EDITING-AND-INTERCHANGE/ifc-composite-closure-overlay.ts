/** 🧵 Binds the one-use numerical proof inside the edition source-open adapter. */
import {neutralProofSource} from "./ifc-composite-neutral-source.ts";
import {compositeAdapterSource} from "./ifc-composite-adapter-source.ts";
import {sealedCompositeGeometry} from "./ifc-composite-sealed-overlay.ts";
import {dirname,relative,resolve} from "node:path";
function once(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("Closure anchor changed: "+a);return s.replace(a,b)}
export function closureGeometry(original:string){
 let s=sealedCompositeGeometry(original);
 s=once(s,'import {claimOwnedCardinals} from "./ifc-owned-composite-proof.ts";\n','');
 s=once(s,'verifyComposite:ReturnType<typeof claimOwnedCardinals>','verifyComposite:CompositeClaims|undefined');
 s=once(s,'capability?:object): GeometryScene {','claimComposite?:(graph:object)=>CompositeClaims|undefined): GeometryScene {');
 s=once(s,'claimOwnedCardinals(capability,graph)',"typeof claimComposite==='function'?claimComposite(graph):undefined");
 s=once(s,'export function projectControlled<V>','interface CompositeClaims{product(id:bigint):boolean;cardinal(point:bigint,circle:bigint):boolean;axis(a:bigint,b:bigint):boolean;equalRadius(a:bigint,b:bigint):boolean;inside(center:bigint,circle:bigint,corners:readonly bigint[]):boolean}\nexport function projectControlled<V>');
 return s;
}
export function closureAdapter(){
 let proof=neutralProofSource();
 proof=once(proof,proof.slice(0,proof.indexOf("\n")+1),"");
 proof=once(proof,"export function claimOwnedCardinals","function claimOwnedCardinals");
 proof=once(proof,"export async function admitOwnedComposite","async function admitOwnedComposite");
 let s=compositeAdapterSource;
 const from=s.indexOf("import {admitOwnedComposite}"),end=s.indexOf("\n",from);if(from<0||end<0)throw Error("issuer import");s=s.slice(0,from)+s.slice(end+1);
 s=once(s,"type Options=","type OpenOptions=");
 s=once(s,"control:Options={}","control:OpenOptions={}");
 s=once(s,"capability:evidence.capability","capability:evidence.capability?((candidate:object)=>claimOwnedCardinals(evidence.capability,candidate)):undefined");
 const adapter=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/ifc-earlier-composite-open.ts"),part=resolve("✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21/🟦️.ts"),rel=relative(dirname(adapter),part).replaceAll(String.fromCharCode(92),"/");
 return 'import {inspectPart21Selected,type Part21Value} from '+JSON.stringify(rel.startsWith(".")?rel:"./"+rel)+';\n'+proof+"\n"+s;
}
