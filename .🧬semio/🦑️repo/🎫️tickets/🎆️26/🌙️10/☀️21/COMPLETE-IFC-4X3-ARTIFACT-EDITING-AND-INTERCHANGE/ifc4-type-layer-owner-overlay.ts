/** 🧱 Share the IFC4 layer-set proof with a distinct type read path. */
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io"),owner=resolve(root,"name-owner.ts"),layer=resolve(root,"layer-usage-proof.ts"),proof=resolve(root,"type-layer-proof.ts");
const one=(source:string,anchor:string,replacement:string)=>{if(source.split(anchor).length!==2)throw Error("type layer owner anchor "+anchor);return source.replace(anchor,()=>replacement)};
export function sharedLayerSetSource(source:string){
 source=one(source,'nonnegative&&n<0','nonnegative&&(n<0||Object.is(n,-0))');
 const start=source.indexOf(' const members=set.args['),end=source.indexOf(' check();return{id:usage.id',start),close=source.indexOf('\n}',end);if(start<0||end<0||close<0||source.indexOf(' const members=set.args[',start+1)>=0)throw Error("type layer set extraction anchor");
 const body=source.slice(start,end),tail=source.slice(close+2),front=source.slice(0,start);
 return front+' const data=await inspectLayerSet(snapshot,set,entities,revision,current,control);check();return{id:usage.id,set:data.id,setName:data.setName,direction:direction.value as "AXIS1"|"AXIS2"|"AXIS3",sense:sense.value as "POSITIVE"|"NEGATIVE",offset,extent,unit:data.unit,layers:data.layers};\n}\n\n/** 🧱 Inspect a source-owned layer set for either occurrence or type. */\nexport async function inspectLayerSet(snapshot:IfcSnapshot,set:IfcEntity,entities:ReadonlyMap<bigint,IfcEntity>,revision:string,current:()=>string,control:TypeMaterialControl){\n const source=snapshot.entities,length=source.length,check=()=>{control.signal.throwIfAborted();if(current()!==revision||snapshot.entities!==source||source.length!==length)throw Error("ifc.layer-usage.stale")};check();if(set.name!=="IFCMATERIALLAYERSET")throw Error("ifc.layer-usage.set");\n'+body+' check();return{id:set.id,setName:optionalText(set.args[slot(set,"LayerSetName","IFCLABEL")]),unit,layers};\n}'+tail;
}
export function typeLayerOwnerSource(source:string){
 const anchor='import {inspectOccurrenceMaterial} from "./occurrence-material-proof.ts";';source=one(source,anchor,anchor+'\nimport {inspectTypeLayer} from "./type-layer-proof.ts";');
 const method=' async inspectTypeLayerDisplay(revision:string,type:bigint,requestId:string,control:PrivateLabelControl){this.#check(revision);if(this.#source===undefined)throw Error("ifc.type-layer.source");const captured=this.#snapshot,proof=await inspectTypeLayer(captured,type,revision,()=>this.revision,control);this.#check(revision);if(captured!==this.#snapshot)throw Error("ifc.type-layer.stale");return{kind:"type-layer-display" as const,revision,requestId,...proof};}\n';return one(source,' async inspectTypeMaterialDisplay(',method+' async inspectTypeMaterialDisplay(');
}
export function typeLayerOwnerUpdates(){return new Map([[owner,typeLayerOwnerSource(readFileSync(owner,"utf8"))],[layer,sharedLayerSetSource(readFileSync(layer,"utf8"))],[proof,readFileSync(resolve(import.meta.dirname,"ifc4-type-layer-proof.ts"),"utf8")]])}
export function register(){const updates=typeLayerOwnerUpdates();plugin({name:"type-layer-owner",setup(builder){builder.onResolve({filter:/type-layer-proof[.]ts$/},args=>({path:resolve(args.resolveDir??dirname(args.importer),args.path)}));for(const [path,contents] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");builder.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
