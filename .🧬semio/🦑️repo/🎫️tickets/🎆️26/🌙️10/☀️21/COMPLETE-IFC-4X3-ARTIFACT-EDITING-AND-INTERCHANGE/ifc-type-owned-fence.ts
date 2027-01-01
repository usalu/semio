/** 🔒 Narrow, bounded in-process source and mesh fence for type-preview diagnostics. */
import type {IfcSnapshot} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts";
import type {IfcGeometryControl} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
export const OWNED_FENCE_LIMITS=Object.freeze({maxValues:4096,maxTextUnits:65536,maxDepth:32,maxMilliseconds:12});
type Control=IfcGeometryControl&{signal:AbortSignal;isCurrent:()=>boolean};
type Budget={values:number;text:number;deadline:number};
const budget=():Budget=>({values:0,text:0,deadline:performance.now()+OWNED_FENCE_LIMITS.maxMilliseconds});
function tick(b:Budget,depth:number,x:unknown){if(++b.values>OWNED_FENCE_LIMITS.maxValues||depth>OWNED_FENCE_LIMITS.maxDepth||performance.now()>b.deadline)throw Error("fence.limit");if(typeof x==="string"&&(b.text+=x.length)>OWNED_FENCE_LIMITS.maxTextUnits)throw Error("fence.text");}
function props(x:object):[string,PropertyDescriptor][]{
 const prototype=Object.getPrototypeOf(x);if(prototype!==(Array.isArray(x)?Array.prototype:Object.prototype))throw Error("fence.prototype");
 const keys=Reflect.ownKeys(x);if(keys.length>OWNED_FENCE_LIMITS.maxValues||keys.some(k=>typeof k!=="string"))throw Error("fence.keys");
 const result:[string,PropertyDescriptor][]=[];for(const k of keys as string[]){const d=Object.getOwnPropertyDescriptor(x,k);if(!d||!("value" in d))throw Error("fence.accessor");result.push([k,d])}return result;
}
function copy(x:unknown,b:Budget,depth:number,ancestors:Set<object>):unknown{
 tick(b,depth,x);if(x===null||typeof x==="string"||typeof x==="bigint"||typeof x==="boolean"||typeof x==="undefined")return x;
 if(typeof x==="number"){if(!Number.isFinite(x))throw Error("fence.number");return x}
 if(typeof x!=="object"||ancestors.has(x))throw Error("fence.value");
 if(Array.isArray(x)&&x.length>OWNED_FENCE_LIMITS.maxValues)throw Error("fence.array");
 ancestors.add(x);const array=Array.isArray(x),out:any=array?[]:{};for(const [k,d] of props(x)){if(array&&k==="length")continue;Object.defineProperty(out,k,{value:copy(d.value,b,depth+1,ancestors),enumerable:d.enumerable,configurable:true,writable:true})}ancestors.delete(x);return Object.freeze(out);
}
function equal(a:unknown,b:unknown,grant:Budget,depth:number):boolean{
 tick(grant,depth,a);if(Object.is(a,b))return a===null||typeof a!=="object";
 if(!a||!b||typeof a!=="object"||typeof b!=="object"||Array.isArray(a)!==Array.isArray(b))return false;
 if(Array.isArray(a)&&a.length>OWNED_FENCE_LIMITS.maxValues)return false;
 const ak=props(a),bk=props(b);if(ak.length!==bk.length)return false;
 for(let i=0;i<ak.length;i++){const [key,ad]=ak[i]!,[other,bd]=bk[i]!;if(key!==other||ad.enumerable!==bd.enumerable||!equal(ad.value,bd.value,grant,depth+1))return false}return true;
}
const captured=(value:unknown)=>copy(value,budget(),0,new Set());
const matches=(actual:unknown,expected:unknown)=>{try{return equal(actual,expected,budget(),0)}catch{return false}};
const active=(control:Control)=>{try{return !control.signal.aborted&&control.isCurrent()===true}catch{return false}};
/** 🧷 Captures a complete small graph atomically and checks both source and output before use. */
export async function prepareOwnedTypePreview(source:IfcSnapshot,id:bigint,control:Control){
 control.signal.throwIfAborted();if(!active(control))return;
 let owned:IfcSnapshot;try{owned=captured(source) as IfcSnapshot}catch{return}
 if(!active(control)||!matches(source,owned))return;
 const geometry=await previewIfc4x3Type(owned,id,control);control.signal.throwIfAborted();
 if(!active(control)||!matches(source,owned))return;
 const meshes=geometry.artifact;if(!meshes)return;
 let meshCapture:unknown;try{meshCapture=captured(meshes)}catch{return}
 const current=()=>active(control)&&matches(source,owned)&&matches(meshes,meshCapture)&&active(control);
 if(!current())return;
 return Object.freeze({meshes,current});
}

/** 🚪 Acquires the loader snapshot only while its operation and revision remain current. */
export async function prepareOwnedTypeLoader(readSnapshot:()=>Promise<IfcSnapshot>,id:bigint,control:Control){
 control.signal.throwIfAborted();if(!active(control))return;const snapshot=await readSnapshot();control.signal.throwIfAborted();if(!active(control))return;
 return prepareOwnedTypePreview(snapshot,id,control);
}

/** 📷 Captures a bounded original graph and fences a live graph against it. */
export function snapshotSourceFence(live:IfcSnapshot,original:IfcSnapshot):()=>boolean{
 const owned=captured(original);if(!matches(live,owned))throw Error("fence.source");
 return ()=>matches(live,owned);
}
