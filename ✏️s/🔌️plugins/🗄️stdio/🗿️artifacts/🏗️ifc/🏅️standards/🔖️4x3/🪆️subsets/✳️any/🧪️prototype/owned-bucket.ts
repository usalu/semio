/** 🧺 Prepares a bounded private render bucket without changing source aliases. */
type Point=[number,number,number];
type Colour=[number,number,number,number];
type Mesh={entityId:bigint;productId?:bigint;name:string;positions:Point[];indices:number[];rgba?:Colour;faceRgba?:Colour[]};
type View={meshes:Mesh[];center:Point;radius:number;textures?:ReadonlyMap<unknown,unknown>};
export type OwnedBucket={readonly kind:'owned-preview-capability'};
export type BucketResult={kind:'ready';bucket:OwnedBucket}|{kind:'limited'|'unavailable'};
const pending=new WeakMap<OwnedBucket,{current:()=>boolean;source:View;view:View;identities:unknown[];sources:object[]}>();
const own=(o:object,k:string)=>{const d=Object.getOwnPropertyDescriptor(o,k);if(!d||!('value' in d))throw Error('bucket.data');return d.value};
const optional=(o:object,k:string)=>{const d=Object.getOwnPropertyDescriptor(o,k);if(!d)return undefined;if(!('value' in d))throw Error('bucket.data');return d.value};
const array=(v:unknown):unknown[]=>{if(!Array.isArray(v)||Object.getPrototypeOf(v)!==Array.prototype||Object.prototype.hasOwnProperty.call(v,Symbol.iterator))throw Error('bucket.array');return v};
const numbers=(v:unknown,n:number)=>{const a=array(v);if(a.length!==n)throw Error('bucket.dimension');return Array.from({length:n},(_,i)=>{const x=own(a,String(i));if(typeof x!=='number'||!Number.isFinite(x))throw Error('bucket.number');return x})};
type Capture={kind:'ready';view:View;identities:unknown[];sources:object[]}|{kind:'limited'|'unavailable'};
function capture(source:View):Capture{
 try{
  if(!source||Object.getPrototypeOf(source)!==Object.prototype)return {kind:'unavailable'};const textures=optional(source,'textures');if(textures!==undefined&&(!(textures instanceof Map)||textures.size))return {kind:'unavailable'};
  const list=array(own(source,'meshes'));if(list.length>128)return {kind:'limited'};const centerSource=own(source,'center'),center=numbers(centerSource,3) as Point,radius=own(source,'radius'),identities:unknown[]=[source,list,centerSource,textures];if(typeof radius!=='number'||!Number.isFinite(radius)||radius<=0)return {kind:'unavailable'};
  let vertices=0,indices=0;const meshes:Mesh[]=[],sources:object[]=[];
  for(let m=0;m<list.length;m++){
   const sourceMesh=own(list,String(m));if(!sourceMesh||typeof sourceMesh!=='object'||Object.getPrototypeOf(sourceMesh)!==Object.prototype||sources.includes(sourceMesh))return {kind:'unavailable'};const positions=array(own(sourceMesh,'positions')),triangles=array(own(sourceMesh,'indices'));identities.push(sourceMesh,positions,triangles);sources.push(sourceMesh);vertices+=positions.length;indices+=triangles.length;if(vertices>128||indices>384||triangles.length%3)return {kind:'limited'};
   const entityId=own(sourceMesh,'entityId'),productId=optional(sourceMesh,'productId'),name=optional(sourceMesh,'name');if(typeof entityId!=='bigint'||productId!==undefined&&typeof productId!=='bigint'||typeof name!=='string')return {kind:'unavailable'};
   if(optional(sourceMesh,'normals')!==undefined||optional(sourceMesh,'normalIndices')!==undefined)return {kind:'unavailable'};
   const copiedPoints=Array.from({length:positions.length},(_,i)=>{const point=own(positions,String(i));identities.push(point);return numbers(point,3) as Point}),copiedIndices=Array.from({length:triangles.length},(_,i)=>{const n=own(triangles,String(i));if(!Number.isSafeInteger(n)||n<0||n>=copiedPoints.length)throw Error('bucket.index');return n as number});
   const base=optional(sourceMesh,'rgba'),colours=optional(sourceMesh,'faceRgba');let rgba:Colour|undefined,faceRgba:Colour[]|undefined;if(base!==undefined){identities.push(base);rgba=numbers(base,4) as Colour;}if(colours!==undefined){const rows=array(colours);identities.push(rows);if(rows.length!==copiedIndices.length/3)return {kind:'unavailable'};faceRgba=Array.from({length:rows.length},(_,i)=>{const colour=own(rows,String(i));identities.push(colour);return numbers(colour,4) as Colour})}
   meshes.push({entityId,productId,name,positions:copiedPoints,indices:copiedIndices,rgba,faceRgba});
  }
  return {kind:'ready',view:{meshes,center,radius},identities,sources};
 }catch{return {kind:'unavailable'}}
}
const equalNumbers=(a:readonly number[]|undefined,b:readonly number[]|undefined)=>a===undefined?b===undefined:b!==undefined&&a.length===b.length&&a.every((x,i)=>Object.is(x,b[i]));
function equalView(a:View,b:View){return Object.is(a.radius,b.radius)&&equalNumbers(a.center,b.center)&&a.meshes.length===b.meshes.length&&a.meshes.every((m,i)=>{const n=b.meshes[i]!;return m.entityId===n.entityId&&m.productId===n.productId&&m.name===n.name&&m.positions.length===n.positions.length&&m.positions.every((p,j)=>equalNumbers(p,n.positions[j]))&&equalNumbers(m.indices,n.indices)&&equalNumbers(m.rgba,n.rgba)&&(m.faceRgba===undefined?n.faceRgba===undefined:n.faceRgba!==undefined&&m.faceRgba.length===n.faceRgba.length&&m.faceRgba.every((c,j)=>equalNumbers(c,n.faceRgba![j])))})}
/** 🧱 Copies a small complete geometry in one bounded turn, then yields while sealing. */
export function* prepareOwnedBucket(source:View,current:()=>boolean):Generator<void,BucketResult>{
 if(!current())return {kind:'unavailable'};yield;if(!current())return {kind:'unavailable'};const first=capture(source);if(first.kind!=='ready')return {kind:first.kind};const captured=first.view;
 for(const mesh of captured.meshes){if(!current())return {kind:'unavailable'};yield;if(!current())return {kind:'unavailable'};for(const point of mesh.positions){if(!current())return {kind:'unavailable'};Object.freeze(point);yield}if(mesh.rgba)Object.freeze(mesh.rgba);if(mesh.faceRgba){for(const colour of mesh.faceRgba){if(!current())return {kind:'unavailable'};Object.freeze(colour);yield}Object.freeze(mesh.faceRgba)}Object.freeze(mesh.positions);Object.freeze(mesh.indices);Object.freeze(mesh)}
 if(!current())return {kind:'unavailable'};Object.freeze(captured.center);Object.freeze(captured.meshes);Object.freeze(captured);const bucket=Object.freeze({kind:'owned-preview-capability' as const});pending.set(bucket,{current,source,view:captured,identities:first.identities,sources:first.sources});return {kind:'ready',bucket};
}
/** 🚦 Commits once after a bounded atomic source recheck and revision fence. */
export function publishOwnedBucket(bucket:OwnedBucket,commit:(view:View,resolveMesh:(source:object)=>Mesh|undefined)=>void):boolean{const ticket=pending.get(bucket);if(!ticket)return false;pending.delete(bucket);if(!ticket.current())return false;const latest=capture(ticket.source);if(latest.kind!=='ready'||!equalView(latest.view,ticket.view)||latest.identities.length!==ticket.identities.length||latest.identities.some((v,i)=>v!==ticket.identities[i])||!ticket.current())return false;const owned=new Map(ticket.sources.map((source,i)=>[source,ticket.view.meshes[i]!]));commit(ticket.view,source=>owned.get(source));return true}
