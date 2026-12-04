import type{ScriptInvocation}from"@semio-tech/process/routing";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"@semio-tech/process/leases";
import{repositoryCacheImagePublicationOptionsV1}from"../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🟦️.ts";
import{beginSealedDependencySetupV1,dependencyStoreEvidenceV1,setupRepositoryDependencyPublicationV1,type DependencyStoreEvidencePortsV1,type DependencyStoreStampPortsV1}from"../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🟦️.ts";
import{currentDependencyStampV1,dependencyStampBypassedV1,dependencyStampContractV1,readDependencyStampV1,sealDependencyStampV1}from"../../../🎛️commands/🗂️registry/🥾️provision/🧷️stamp/🟦️.ts";
import{sayCachingV1}from"../../../⚡️caching/📖️texts/🟦️.ts";

/** 🔌️ The effects of the sealed store setup, replaceable by a law that must not touch an image. */
export type SealedDependencySetupPortsV1=Readonly<{evidence:DependencyStoreEvidencePortsV1;stamp:DependencyStoreStampPortsV1;fund(revalidate:()=>Promise<boolean>):Promise<void>;say():void}>;

/** 🧷️ Funds the dependency store of `repo tools setup all` only when its sealed stamp no longer vouches for it: an unchanged store takes no lease and runs no preparation, so readers of the image are never held back by setup; a changed one is funded as before, asks again for the seal once it holds the image, and is sealed afterwards. */
export async function setupDependencyStoreSealedV1(invocation:ScriptInvocation,control:ResourceLeaseControl,root:string,ports?:SealedDependencySetupPortsV1):Promise<void>{
 const actual=ports??{
  evidence:dependencyStoreEvidenceV1(repositoryCacheImagePublicationOptionsV1(invocation,control,"dependencies"),()=>checkResourceLeaseControl(control)),
  stamp:{key:currentDependencyStampV1,sealed:row=>readDependencyStampV1(row,dependencyStampContractV1.storeFile),seal:(row,key)=>sealDependencyStampV1(row,key,dependencyStampContractV1.storeFile),bypassed:dependencyStampBypassedV1(process.env)},
  fund:revalidate=>setupRepositoryDependencyPublicationV1(invocation,control,revalidate),
  say:()=>sayCachingV1("dependency-store.sealed-current")
 },sealed=await beginSealedDependencySetupV1(root,actual.evidence,actual.stamp);
 checkResourceLeaseControl(control);
 if(sealed.current){actual.say();return;}
 await actual.fund(async()=>(await beginSealedDependencySetupV1(root,actual.evidence,actual.stamp)).current);await sealed.seal();checkResourceLeaseControl(control);
}
