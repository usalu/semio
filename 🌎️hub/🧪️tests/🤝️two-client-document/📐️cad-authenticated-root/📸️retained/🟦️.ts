import {join,resolve} from "node:path";
import {checkoutSnapshotBaseOfV1,checkoutSnapshotIdV1,withExistingCheckoutSnapshotV1} from "../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
const policy=schema.definitions.Policy.const;
export const HUB_CAD_RETAINED_DIGEST_ENV_V1=policy.environment;
/** 🔎️ Parses only the explicit private CAD snapshot request; it grants no authority. */
export function readHubCadRetainedDigestV1(scope:string,value:string|undefined):string|undefined{if(value===undefined)return;if(scope!==policy.scope||!new RegExp(schema.definitions.Digest.pattern,"u").test(value))throw Error("Exact private CAD retained source digest required");return value;}
/** 🔒️ Holds the official repository snapshot and matches its full digest and Original source. */
export function withHubCadRetainedSnapshotV1<T>(workspace:string,originalSource:string,digest:string,signal:AbortSignal,body:(snapshot:Readonly<{root:string;digest:string}>)=>Promise<T>):Promise<T>{readHubCadRetainedDigestV1(policy.scope,digest);const root=resolve(workspace),original=resolve(originalSource);if(root!==workspace||original!==originalSource)throw Error("Canonical original CAD checkout required");const id=checkoutSnapshotIdV1(digest),selected=join(checkoutSnapshotBaseOfV1(root,id),id);if(original!==root&&original!==selected)throw Error("Retained CAD cut must match Original source");return withExistingCheckoutSnapshotV1(root,selected,signal,async snapshot=>{if(snapshot.digest!==digest)throw Error("Exact retained CAD snapshot digest required");return body(snapshot);});}
