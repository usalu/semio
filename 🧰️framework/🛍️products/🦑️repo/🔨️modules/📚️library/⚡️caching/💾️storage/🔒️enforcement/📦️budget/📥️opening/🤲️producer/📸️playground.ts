import type {ScriptInvocation} from "@semio-tech/process/routing";
import type {ResourceLeaseControl} from "@semio-tech/process/leases";
import {repositoryCacheBudgetV1} from "../../🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../🟦️.ts";
import {openRepositoryCachePartitionV1} from "../♻️reset/🟦️.ts";
import {withRepositoryCacheStoreV1} from "../🏪️store/🟦️.ts";
import {productProducerResourceV1,withProductProducerLifetimeV1} from "./🟦️.ts";

/** 🧷️ Retains the prepared playground's products against whole-image replacement. */
export async function withPreparedPlaygroundProductsV1<T>(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl,body:()=>Promise<T>):Promise<T>{
 const leases=await openRepositoryCachePartitionV1(workspace,"leases",control);
 try{
  const request={directory:repositoryLeaseDirectoryV1(workspace),resource:productProducerResourceV1(repositoryCacheBudgetV1(workspace).partitions.products.directory),control};
  return await withProductProducerLifetimeV1(request,run=>withRepositoryCacheStoreV1(workspace,"products",invocation,control,run),body);
 }finally{await leases.close();}
}
