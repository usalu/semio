import type {BunLockGraphV1} from "../🟨️.mjs";
export const component:"bun-lock";
export function wire(registry:{coordinates:{buildPath(path:string):string}}):void;
export function bunLockGraph(lock:Readonly<Record<string,unknown>>,patches?:Readonly<Record<string,Uint8Array|string>>):BunLockGraphV1;
export function readBunLockGraph(workspaceRoot:string):BunLockGraphV1;
export function bunLockCacheHash():string;
export let BUN_LOCK_CACHE:Readonly<{root:string;source:string;parsed:unknown;hash:string;model:BunLockGraphV1}>|undefined;
