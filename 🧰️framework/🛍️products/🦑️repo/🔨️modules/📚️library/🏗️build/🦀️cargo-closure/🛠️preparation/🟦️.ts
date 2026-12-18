import {join,resolve} from "node:path";
import {closeCargoInvocationV1,selectionOfV1,type CloseInputV1,type FullInvocationV1} from "../🔌️invocation/🟦️.ts";

/** 🛠️ The closed workspace a preparation works on: the manifest `fetch` reads, the manifests of the closure crates (the roster the receipt is bound to, relative to the checkout) and the digest of the generated workspace. */
export type ClosedPreparationV1=Readonly<{kind:"closed";target:string;manifests:readonly string[];digest:string;notice:string}>;
/** 🔒️ What a preparation of a workspace manifest and its selected packages reads: the closure of exactly those packages; the lock is the one of the root, settled offline and, when the closure is not fetched yet, once more with the network (`lockWithinV1` holds in both: no version moves). */
export type ClosePreparationInputV1=Readonly<{root:string;manifest:string;packages:readonly string[];environment?:Readonly<Record<string,string|undefined>>;directory?:string;signal?:AbortSignal}>;

/** 🧭️ Closes the preparation of `manifest` for `packages`, or says why the whole workspace must be prepared (a selection that is no list of crates, a lock that is stale for the closure, a manifest that cannot be read).
 * @see ../🔌️invocation/🟦️.ts
 * @see ../🧪️tests/🛠️preparation/🟦️.ts */
export function closePreparationV1(input:ClosePreparationInputV1):ClosedPreparationV1|FullInvocationV1{
 const root=resolve(input.root),manifest=resolve(root,input.manifest),request=(online:boolean):CloseInputV1=>({root,cwd:root,args:["check","--locked","--manifest-path",manifest,...input.packages.flatMap(name=>["-p",name])],...input.environment===undefined?{}:{environment:input.environment},...input.directory===undefined?{}:{directory:input.directory},...input.signal===undefined?{}:{signal:input.signal},online});
 if(input.packages.length===0)return closeCargoInvocationV1({...request(false),args:["check","--workspace","--manifest-path",manifest]}) as FullInvocationV1;
 let answer=closeCargoInvocationV1(request(false));
 if(answer.kind==="full"&&answer.reason==="lock")answer=closeCargoInvocationV1(request(true));
 if(answer.kind==="full")return answer;
 const target=selectionOfV1(answer.args)!.manifest!;
 return Object.freeze({kind:"closed",target,notice:answer.notice,digest:answer.workspace.digest,manifests:Object.freeze(answer.workspace.crates.map(crate=>crate==="."?"Cargo.toml":join(crate,"Cargo.toml").split("\\").join("/")))});
}
