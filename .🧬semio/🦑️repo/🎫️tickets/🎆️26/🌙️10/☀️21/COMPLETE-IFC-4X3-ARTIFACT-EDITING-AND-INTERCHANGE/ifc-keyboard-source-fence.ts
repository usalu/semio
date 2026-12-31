/** 🔐 Bounded experimental ownership seal for published preview source buffers. */
type Mesh={positions:number[][];indices:number[]};
type View={meshes:Mesh[]};
const certificates=new WeakSet<object>();
const data=(object:object,key:string,value:unknown)=>{const d=Object.getOwnPropertyDescriptor(object,key);return !!d&&'value' in d&&d.value===value};
const plainArray=(value:unknown):value is unknown[]=>Array.isArray(value)&&Object.getPrototypeOf(value)===Array.prototype&&!Object.prototype.hasOwnProperty.call(value,Symbol.iterator);
/** 🛡️ Only the same completely sealed view carries a source-ownership certificate. */
export function sourceViewSealed(view:View):boolean{return certificates.has(view)}
/** 🧊 Seals bounded published arrays cooperatively; cancellation never certifies partial work. */
export function* sealViewSources(view:View):Generator<number,boolean>{
 if(certificates.has(view))return true;
 try{
  if(!view||!data(view,'meshes',view.meshes)||!plainArray(view.meshes)||view.meshes.length>2048)return false;let vertices=0,indices=0;
  for(let m=0;m<view.meshes.length;m++){yield 0;const mesh=view.meshes[m];if(!mesh||!data(view.meshes,String(m),mesh)||!data(mesh,'positions',mesh.positions)||!data(mesh,'indices',mesh.indices)||!plainArray(mesh.positions)||!plainArray(mesh.indices)||mesh.indices.length%3!==0)return false;vertices+=mesh.positions.length;indices+=mesh.indices.length;if(vertices>6144||indices>6144)return false}
  Object.freeze(view);Object.freeze(view.meshes);vertices=0;indices=0;
  for(let m=0;m<view.meshes.length;m++){yield 0;const mesh=view.meshes[m];if(!mesh||!data(view.meshes,String(m),mesh)||!data(mesh,'positions',mesh.positions)||!data(mesh,'indices',mesh.indices)||!plainArray(mesh.positions)||!plainArray(mesh.indices)||mesh.indices.length%3!==0)return false;vertices+=mesh.positions.length;indices+=mesh.indices.length;if(vertices>6144||indices>6144)return false;Object.freeze(mesh);Object.freeze(mesh.positions);Object.freeze(mesh.indices);
   for(let i=0;i<mesh.indices.length;i++){yield 0;const n=mesh.indices[i];if(!data(mesh.indices,String(i),n)||!Number.isSafeInteger(n)||n! < 0||n! >= mesh.positions.length)return false}
   for(let i=0;i<mesh.positions.length;i++){yield 0;const point=mesh.positions[i];if(!data(mesh.positions,String(i),point)||!plainArray(point)||point.length!==3||!['0','1','2'].every(k=>{const d=Object.getOwnPropertyDescriptor(point,k);return !!d&&'value' in d&&typeof d.value==='number'}))return false;Object.freeze(point)}
  }
  certificates.add(view);return true;
 }catch{return false}
}
