import {openRepositoryCachePartitionV1} from "../../../💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts";
import {RepositoryCacheImageAbsentErrorV1} from "../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🛡️ Opens only an existing Rust image, leaving its exact lease and maintenance custody to its caller. */
export async function openExistingInactiveRustV1(workspace:string,control:ResourceLeaseControl,open:typeof openRepositoryCachePartitionV1=openRepositoryCachePartitionV1){
 try{return await open(workspace,"rust",control,"existing");}
 catch(error){if(error instanceof RepositoryCacheImageAbsentErrorV1&&error.partition==="rust")return undefined;throw error;}
}
