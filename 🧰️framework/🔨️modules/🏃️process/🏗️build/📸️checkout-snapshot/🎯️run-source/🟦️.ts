import {basename,resolve} from "node:path";
import {checkoutSnapshotOfV1,checkoutSnapshotPathV1,holdCheckoutSnapshotV1,requireCheckoutSnapshotRootV1} from "../🟦️.ts";
import { refuseProcessV1 } from "../../../📖️texts/🟦️.ts";

/** 🎯️ The one immutable managed checkout of the live tree that every compiling route of one run reads: the live `origin`, the snapshot `root` and its sealed `digest`. */
export type RunSourceV1=Readonly<{root:string;origin:string;digest:string}>;

/** 🌱️ The environment variable that carries a run source to the child processes of its run. */
export const RUN_SOURCE_ENVIRONMENT_V1="SEMIO_RUN_SOURCE";

/** 🔏️ Proves `root` is a sealed managed checkout of `origin` and holds it for this process, so no route reads the live tree for the rest of the run.
 * @see ../🟦️.ts */
export async function holdRunSourceV1(root:string,origin:string,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<RunSourceV1>{
 const directory=resolve(root),live=resolve(origin);
 if(directory===live||!checkoutSnapshotOfV1(directory,live,environment))throw refuseProcessV1("invalid","build.managed-checkout-snapshot-of-the-live-tree");
 const proof=await requireCheckoutSnapshotRootV1(directory,live,environment);
 await holdCheckoutSnapshotV1(live,basename(directory),environment);
 return Object.freeze({root:directory,origin:live,digest:proof.digest});
}

/** 🔁️ Rebases an absolute live path onto the run source; paths outside the live tree are returned unchanged. */
export function runSourcePathV1(source:RunSourceV1,path:string):string{return checkoutSnapshotPathV1(source,path);}

/** 🦀️ The Cargo producer options that compile the snapshot with the live tree as its provenance origin. */
export function runSourceCargoV1<C>(source:RunSourceV1,control:C):Readonly<{sourceRoot:string;liveSourceOrigin:Readonly<{workspace:string;control:C}>}>{
 return Object.freeze({sourceRoot:source.root,liveSourceOrigin:Object.freeze({workspace:source.origin,control})});
}

/** 🌱️ The child-process environment that carries `source`. */
export function runSourceEnvironmentV1(source:RunSourceV1):Readonly<Record<string,string>>{
 return Object.freeze({[RUN_SOURCE_ENVIRONMENT_V1]:JSON.stringify({root:source.root,origin:source.origin,digest:source.digest})});
}

/** 🧷️ The environment variable that names the snapshot a run owns: it is what the run builds from, what it judges its components against, and what a restarted run continues on. */
export const OWNED_SOURCE_SNAPSHOT_ENVIRONMENT_V1="SEMIO_OWNED_SOURCE_SNAPSHOT";

/** 🧷️ The environment additions that make `root` the snapshot this run owns. */
export function ownedSourceSnapshotEnvironmentV1(root:string):Readonly<Record<string,string>>{
 return Object.freeze({[OWNED_SOURCE_SNAPSHOT_ENVIRONMENT_V1]:root});
}

/** ⚖️ The tree the sources of a `workspace` component are judged against: the owned snapshot of this workspace, else the live tree. */
export function judgedSourceRootV1(workspace:string,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const owned=environment[OWNED_SOURCE_SNAPSHOT_ENVIRONMENT_V1];
 return owned!==undefined&&checkoutSnapshotOfV1(owned,resolve(workspace),environment)?resolve(owned):workspace;
}

/** 🔁️ Holds the snapshot this run owns, or `undefined` when it owns none yet; anything but a sealed checkout of `workspace` is refused. */
export async function holdOwnedRunSourceV1(environment:Readonly<Record<string,string|undefined>>,workspace:string):Promise<RunSourceV1|undefined>{
 const owned=environment[OWNED_SOURCE_SNAPSHOT_ENVIRONMENT_V1];
 return owned===undefined?undefined:holdRunSourceV1(owned,workspace,environment);
}

/** 📥️ Reads the run source a parent run published for `workspace`, or `undefined` when none applies; a value that is not exactly a managed checkout of `workspace` is refused. */
export function runSourceOfEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,workspace:string):RunSourceV1|undefined{
 const text=environment[RUN_SOURCE_ENVIRONMENT_V1];
 if(text===undefined)return undefined;
 let value:unknown;
 try{value=JSON.parse(text);}catch{throw refuseProcessV1("invalid","build.exact-run-source-required");}
 const row=value as Partial<Record<keyof RunSourceV1,unknown>>;
 if(!value||typeof value!=="object"||typeof row.root!=="string"||typeof row.origin!=="string"||typeof row.digest!=="string"||!/^[0-9a-f]{64}$/u.test(row.digest)||Object.keys(value).length!==3)throw refuseProcessV1("invalid","build.exact-run-source-required");
 if(resolve(row.origin)!==resolve(workspace))return undefined;
 if(resolve(row.root)===resolve(row.origin)||!checkoutSnapshotOfV1(row.root,row.origin,environment))throw refuseProcessV1("invalid","build.managed-checkout-snapshot-of-the-live-tree");
 return Object.freeze({root:resolve(row.root),origin:resolve(row.origin),digest:row.digest});
}
