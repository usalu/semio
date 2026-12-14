import {resolve} from "node:path";

type SnapshotEnvironment=Readonly<{SEMIO_UNIT_CACHE_SNAPSHOT_ROOT:string;SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN:string;SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:string}>;
type ReadSnapshot=(source:string,workspace:string)=>Promise<Readonly<Record<string,string>>>;
/** 📸️ Names only the held source whose independently read checkout receipt matches the driver proof. */
export async function componentSourceEnvironmentV1(workspace:string,source:string,digest:string|undefined,read:ReadSnapshot):Promise<Readonly<{SEMIO_UNIT_CACHE_SNAPSHOT_ROOT:string|undefined;SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN:string|undefined;SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:string|undefined}>>{
 const origin=resolve(workspace),root=resolve(source);if(root===origin)return Object.freeze({SEMIO_UNIT_CACHE_SNAPSHOT_ROOT:undefined,SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN:undefined,SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST:undefined});
 if(digest===undefined||!/^[a-f0-9]{64}$/u.test(digest))throw Error("Held component source digest required");const actual=await read(root,origin);
 if(actual.SEMIO_UNIT_CACHE_SNAPSHOT_ROOT!==root||actual.SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN!==origin||actual.SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST!==digest)throw Error("Held component source receipt differs");return Object.freeze({...actual} as SnapshotEnvironment);
}
