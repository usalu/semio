export type ReplicaViewDifferenceV1=Readonly<{files:number;onlyThere:number;onlyHere:number}>;
export type ReplicaViewIdentityV1=Readonly<{origin:string;digest:string}>;
export type ReplicaViewObservationV1=ReadonlyMap<string,ReplicaViewDifferenceV1|null>;
export type ReplicaViewTraceV1=<T>(phase:"plan"|"plan.roster"|"plan.attestations"|"plan.retirements"|"plan.heads"|"views"|"verdict",read:()=>Promise<T>)=>Promise<T>;
export type ReplicaViewReaderV1=(reference:ReplicaViewIdentityV1,targets:readonly ReplicaViewIdentityV1[])=>Promise<ReplicaViewObservationV1|undefined>;

/** 🌳️ The paths whose state differs between two views: the union of the paths of the lines only one side shows (the first three characters of a line are its state), each counted once. */
export function treeDifferenceV1(onlyThere:readonly string[],onlyHere:readonly string[]):ReplicaViewDifferenceV1{
 const pathOf=(line:string):string=>line.slice(3),there=new Set(onlyThere.map(pathOf)),here=new Set(onlyHere.map(pathOf)),all=new Set([...there,...here]);
 return Object.freeze({files:all.size,onlyThere:[...there].filter(path=>!here.has(path)).length,onlyHere:[...here].filter(path=>!there.has(path)).length});
}

