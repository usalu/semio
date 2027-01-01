/** 🧷 Retains bounded authored corner occurrences for a private type mesh. */
type Mesh=Readonly<{indices:number[];normalIndices?:number[]}>;
type Owner=Readonly<{typeId:bigint;mapId:bigint;itemId:bigint}>;
type Permutation=readonly [0,1,2]|readonly [0,2,1];
/** 🪪 Records index correspondence only, not current source or texture authority. */
export interface IfcTypeCornerWitness extends Owner {
 readonly permutation:Permutation;
 readonly sourceIndices:readonly number[];
 readonly sourceNormalIndices?:readonly number[];
}
export const TYPE_CORNER_LIMIT=3072;
const witnesses=new WeakMap<object,IfcTypeCornerWitness>();
/** 📥 Copies source corner indices before any reflected winding reversal. */
export function* stageTypeCornerWitness(mesh:Mesh,owner:Owner,reverse:boolean):Generator<void,IfcTypeCornerWitness|undefined,void>{
 yield;const n=mesh.indices.length;
 if(!Number.isSafeInteger(n)||n<3||n%3!==0||n>TYPE_CORNER_LIMIT||mesh.normalIndices&&mesh.normalIndices.length!==n)return;
 const indices:number[]=[],normals:number[]|undefined=mesh.normalIndices?[]:undefined;
 for(let i=0;i<n;i++){yield;const value=mesh.indices[i]!,normal=mesh.normalIndices?.[i];if(!Number.isSafeInteger(value)||value<0||normals&&(!Number.isSafeInteger(normal)||normal!<0))return;indices.push(value);if(normals)normals.push(normal!)}
 const permutation=Object.freeze(reverse?[0,2,1] as const:[0,1,2] as const);
 return Object.freeze({...owner,permutation,sourceIndices:Object.freeze(indices),...normals?{sourceNormalIndices:Object.freeze(normals)}:{}});
}
/** 🔁 Reverses positions and optional normal indices in the same private mesh. */
export function* reverseTypeTriangleCorners(mesh:Mesh):Generator<void,void,void>{
 if(mesh.indices.length%3!==0||mesh.normalIndices&&mesh.normalIndices.length!==mesh.indices.length)throw Error("type.corner-shape");
 for(let i=0;i<mesh.indices.length;i+=3){yield;[mesh.indices[i+1],mesh.indices[i+2]]=[mesh.indices[i+2]!,mesh.indices[i+1]!];if(mesh.normalIndices)[mesh.normalIndices[i+1],mesh.normalIndices[i+2]]=[mesh.normalIndices[i+2]!,mesh.normalIndices[i+1]!]}
}
/** 📌 Associates the witness with the exact returned mesh object. */
export function commitTypeCornerWitness(mesh:object,witness:IfcTypeCornerWitness|undefined):void{if(witness)witnesses.set(mesh,witness)}
/** 🔎 Borrows a captured index-only witness; callers must perform its currentness check. */
export function readTypeCornerWitness(mesh:object):IfcTypeCornerWitness|undefined{return witnesses.get(mesh)}
/** 🧭 Checks owner and all live index occurrences against the captured permutation. */
export function* checkTypeCornerWitnessSteps(mesh:Mesh,owner:Owner):Generator<void,boolean,void>{
 const witness=witnesses.get(mesh);yield;if(!witness||witness.typeId!==owner.typeId||witness.mapId!==owner.mapId||witness.itemId!==owner.itemId||mesh.indices.length!==witness.sourceIndices.length||!!mesh.normalIndices!==!!witness.sourceNormalIndices||mesh.normalIndices&&mesh.normalIndices.length!==mesh.indices.length)return false;
 for(let i=0;i<mesh.indices.length;i++){yield;const source=Math.floor(i/3)*3+witness.permutation[i%3]!;if(mesh.indices[i]!==witness.sourceIndices[source]||mesh.normalIndices&&mesh.normalIndices[i]!==witness.sourceNormalIndices![source])return false}
 return true;
}
