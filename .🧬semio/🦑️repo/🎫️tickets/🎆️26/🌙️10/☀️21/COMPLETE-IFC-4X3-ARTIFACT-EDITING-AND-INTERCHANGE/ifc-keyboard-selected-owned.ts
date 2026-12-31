/** 🧰 Stages a bounded selected-body owner handoff without touching old aliases. */
import {prepareOwnedBucket,publishOwnedBucket} from './ifc-keyboard-owned-bucket.ts';
type Point=[number,number,number];
type Mesh={entityId:bigint;productId?:bigint;name:string;positions:Point[];indices:number[];rgba?:[number,number,number,number];faceRgba?:[number,number,number,number][]};
type Bounds={min:Point;max:Point};
type Base={meshes:Mesh[];meshBounds?:ReadonlyMap<unknown,unknown>;productBounds?:ReadonlyMap<unknown,unknown>;textures?:ReadonlyMap<unknown,unknown>;texture?:unknown};
type Framing={center:Point;radius:number;work:number;bounds:Bounds;meshBounds:Map<Mesh,Bounds>;productBounds:Map<string,Bounds>};
function frame(meshes:Mesh[]):Framing{
 const meshBounds=new Map<Mesh,Bounds>(),productBounds=new Map<string,Bounds>(),low:Point=[Infinity,Infinity,Infinity],high:Point=[-Infinity,-Infinity,-Infinity];let total=0,work=0;
 for(const mesh of meshes){total+=mesh.positions.length;work+=mesh.positions.length+mesh.indices.length/3;if(!mesh.positions.length)continue;const min:Point=[Infinity,Infinity,Infinity],max:Point=[-Infinity,-Infinity,-Infinity];for(const point of mesh.positions)for(let k=0;k<3;k++){min[k]=Math.min(min[k]!,point[k]!);max[k]=Math.max(max[k]!,point[k]!)}const bounds={min,max};meshBounds.set(mesh,bounds);const id=String(mesh.productId??mesh.entityId),old=productBounds.get(id);productBounds.set(id,old?{min:min.map((n,k)=>Math.min(n,old.min[k]!)) as Point,max:max.map((n,k)=>Math.max(n,old.max[k]!)) as Point}:bounds);for(let k=0;k<3;k++){low[k]=Math.min(low[k]!,min[k]!);high[k]=Math.max(high[k]!,max[k]!)}}
 if(!total)return {center:[0,0,0],radius:1,work:0,bounds:{min:[0,0,0],max:[0,0,0]},meshBounds,productBounds};const center=low.map((n,k)=>n/2+high[k]!/2) as Point,radius=Math.max(...high.map((n,k)=>n/2-low[k]!/2),5e-10);return {center,radius,work,bounds:{min:low,max:high},meshBounds,productBounds};
}
/** 🚦 Publishes only a complete empty-base, untextured, current selected product. */
export async function publishSelectedOwned(options:{base:Base;meshes:Mesh[];product:string;current:()=>boolean;checkpoint:(completed:number)=>Promise<void>;commit:(meshes:Mesh[],framing:Framing,products:Map<string,Mesh|null>)=>void}):Promise<'published'|'fallback'|'stale'>{
 const {base,meshes,product,current,checkpoint,commit}=options,baseMeshes=base.meshes,baseTextures=base.textures,baseTexture=base.texture,baseMeshBounds=base.meshBounds,baseProductBounds=base.productBounds;
 const fresh=()=>current()&&base.meshes===baseMeshes&&baseMeshes.length===0&&base.meshBounds===baseMeshBounds&&(!baseMeshBounds||baseMeshBounds.size===0)&&base.productBounds===baseProductBounds&&(!baseProductBounds||baseProductBounds.size===0)&&base.textures===baseTextures&&(!baseTextures||baseTextures.size===0)&&base.texture===baseTexture&&!baseTexture;
 if(!current())return 'stale';if(!fresh()||!meshes.length||meshes.some(m=>String(m.productId)!==product))return 'fallback';const source={meshes,center:[0,0,0] as Point,radius:1},steps=prepareOwnedBucket(source,fresh);let result:ReturnType<typeof steps.next>,work=0;
 try{result=steps.next();while(!result.done){if(!fresh())return 'stale';if(++work%64===0)await checkpoint(work);if(!fresh())return 'stale';result=steps.next()}}finally{steps.return({kind:'unavailable'})}
 if(!fresh())return 'stale';if(result.value.kind!=='ready')return 'fallback';const published=publishOwnedBucket(result.value.bucket,view=>{const owned=view.meshes,framing=frame(owned),products=new Map<string,Mesh|null>();for(const m of owned){if(m.productId===undefined)continue;const id=String(m.productId);products.set(id,products.has(id)?null:m)}commit(owned,framing,products)});return published?'published':'stale';
}
