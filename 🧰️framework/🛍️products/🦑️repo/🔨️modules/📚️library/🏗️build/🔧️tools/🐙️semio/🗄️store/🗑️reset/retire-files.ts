import type {BigIntStats} from "node:fs";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {repositoryCacheStoreProductsWriterV1,type RepositoryCacheStoreV1} from "../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
import {profileMarkV1} from "../../../../⏱️profile/🟨️.mjs";
import {project} from "../../../../🕸️graph/🔍️projection/👓️reader/🟦️.ts";
import schema from "./retirement.json" with {type:"json"};
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
const policy=schema.definitions.Policy.const;
export const maximumNativeRetirementRowsV1=policy.maximumRows;
export const nativeProductsRetirementAvailableV1=()=>process.platform==="darwin"&&process.env[policy.environment]==="1";

type Candidate=Readonly<{index:number;path:string;facts:BigIntStats;parent:BigIntStats}>;

/** 📦️ Borrows the live Original writer for a bounded chunk of portable ordinary leaves. */
export async function retireOriginalProductsFilesV1(root:string,invocation:ScriptInvocation,phase:ResourceLeaseControl,
 store:RepositoryCacheStoreV1,candidates:readonly Candidate[]):Promise<ReadonlySet<number>>{
 if(!nativeProductsRetirementAvailableV1()||!candidates.length)return new Set();
 const selected=candidates.slice(0,policy.maximumRows);
 const bindings=repositoryCacheStoreProductsWriterV1(store,root);
 const identity=(facts:BigIntStats)=>facts.dev+":"+facts.ino;
 const rows=selected.map(({path,parent,facts})=>({
  path,parentIdentity:identity(parent),identity:identity(facts),mode:Number(facts.mode),bytes:String(facts.size),
  modified:String(facts.mtimeNs),changed:String(facts.ctimeNs),
 }));
 const request={version:policy.version,operation:policy.operation,...bindings,rows};
 if(Buffer.byteLength(JSON.stringify(request))>policy.maximumRequestBytes)return new Set();
 const response=await project(root,request,invocation,phase);
 if(response===undefined)return new Set();
 if(response.retired!==rows.length)throw refuseBuildV1("invalid","tools.exact-native-products-retirement-result-required");
 profileMarkV1("semio.products-reset.native-retired");
 return new Set(selected.map(row=>row.index));
}
