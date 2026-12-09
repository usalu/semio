import{execFile}from"node:child_process";
import{dirname,join}from"node:path";
import{attachNativeImageV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔗️attach/🟦️.ts";
import{nativeImageMountPointMountedV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🟦️.ts";
import{repositoryCachePartitionRootDataV1}from"../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import{refuseBuildV1}from"../../../../📖️texts/🟦️.ts";

/** 🔌️ What the start of the cache role asks of the machine: whether the mount is live, and the shared attach of one image (the StorageKit probe and the hdiutil fallback live inside it). */
export type ProductsImagePortsV1=Readonly<{platform:string;mounted(mount:string):boolean;attach(mount:string,image:string):Promise<string>}>;
const run=(program:string,args:readonly string[]):Promise<string>=>new Promise((done,fail)=>{execFile(program,[...args],{timeout:180000,maxBuffer:1<<20},(error,stdout,stderr)=>error?fail(Object.assign(error,{message:error.message+" "+stderr})):done(String(stdout)));});
/** 🏭️ The real ports: the live mount check and `attachNativeImageV1` over the system commands. */
export const realProductsImagePortsV1:ProductsImagePortsV1=Object.freeze({platform:process.platform,mounted:nativeImageMountPointMountedV1,attach:(mount,image)=>attachNativeImageV1(run,mount,image)});
/** 🧷️ Makes sure the `products` fixed image, which holds the index `fleet-cache-index`, is attached before the cache role opens it: a detached image is attached through the shared attach primitive, and an attach that fails is a typed refusal that names the image and the cause, so the supervisor restarts on its own back-off with a reason instead of looping on a missing partition. Resolves with what it did.
 * @see ../🟦️.ts */
export async function ensureProductsImageAttachedV1(root:string,ports:ProductsImagePortsV1=realProductsImagePortsV1):Promise<"mounted"|"attached"|"native">{
 if(ports.platform!=="darwin")return"native";
 const mount=repositoryCachePartitionRootDataV1(root,"products"),image=join(dirname(mount),"fixed.dmg");
 if(ports.mounted(mount))return"mounted";
 try{await ports.attach(mount,image);}catch(error){throw refuseBuildV1("failed","remote-execution.the-products-image-could-not-be-attached",{image,reason:String((error as Error)?.message??error).slice(0,300)});}
 if(!ports.mounted(mount))throw refuseBuildV1("failed","remote-execution.the-products-image-could-not-be-attached",{image,reason:"the mount point is not a mount after the attach"});
 return"attached";
}
