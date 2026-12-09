import {resolve,sep} from "node:path";

/** 🏠️ The original workspace a caller may act in, or `undefined`: a path of the original checkout stays as it is, a path of the caller's own frozen snapshot root maps to the original it copies (the snapshot only mirrors `.cache` as links into the original, so every cache path comes from the real `.cache`). The identity comes from the caller's issued capabilities, never from the environment of the process that checks. */
export function ownedWorkspaceOfV1(authority:Readonly<{root:string;original:string}>,workspace:string):string|undefined{
 const caller=resolve(authority.root),original=resolve(authority.original),candidate=resolve(workspace),within=(base:string):boolean=>candidate===base||candidate.startsWith(base+sep);
 return caller!==original&&within(caller)?original:within(original)?workspace:undefined;
}

export {frozenOriginOfV1,machineRootOfV1,sameCheckoutRootsV1,sameWorkspaceCheckoutV1,workspaceCallerV1} from "./🟨️.mjs";
