/** 🫥️ Contract of the existing-only open: collection and status only open images that are born, so a wiped state root is read and reports nothing instead of provisioning (and being refused for) an image that does not exist; a partly populated root collects only the images it has. The independent check is the file system (`existsSync` of every partition directory).
 * @see ../../📥️opening/🏪️store/🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync} from "node:fs";
import {createIssuedResourceControlV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {privateRepositoryWorkspaceV1} from "../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import {repositoryCacheBudgetV1,repositoryPartitionBornV1,type RepositoryCachePartitionIdV1} from "../../🟦️.ts";
import {withExistingRepositoryCacheStoreV1} from "../../📥️opening/🏪️store/🟦️.ts";
import {openRepositoryCachePartitionV1} from "../../📥️opening/♻️reset/🟦️.ts";
import {withExistingBazelStorageV1} from "../../../../../../🏗️build/🔧️tools/🏗️bazel/💾️storage/🟦️.ts";
import {collectBazelCacheV1} from "../../../../../../🏗️build/🔧️tools/🏗️bazel/📜️script.ts";

declareLibraryBuildTestEnvelopeV1({suite:"storage-budget-existing-only"});
const repository=await privateRepositoryWorkspaceV1(),absent:readonly RepositoryCachePartitionIdV1[]=["tools","dependencies","products","graph"];
const present=(id:RepositoryCachePartitionIdV1)=>existsSync(repositoryCacheBudgetV1(repository.root).partitions[id].directory);

test("an existing-only open of a root without images answers absent and creates nothing",()=>repository.invoke(async original=>{
 const control=createIssuedResourceControlV1(original,"cache:existing-only",0);
 for(const id of absent){
  expect(repositoryPartitionBornV1(repository.root,id),id).toBe(false);
  expect(await withExistingRepositoryCacheStoreV1(repository.root,id,original,control,async()=>"opened"),id).toBeUndefined();
  await expect(openRepositoryCachePartitionV1(repository.root,id,control,"existing")).rejects.toMatchObject({name:"RepositoryCacheImageAbsentErrorV1"});
  expect(present(id),id).toBe(false);
 }
}));

test("gc of a root without images reports nothing to collect and creates no image",()=>repository.invoke(async original=>{
 const control=createIssuedResourceControlV1(original,"cache:existing-only-gc",0);
 expect(await withExistingBazelStorageV1(repository.root,original,control,async()=>"opened")).toBeUndefined();
 for(const area of ["bazel-pool","bazel-workspaces"])for(const dryRun of [true,false]){
  const line=await collectBazelCacheV1(repository.root,original,control,{dryRun,language:"en",signal:new AbortController().signal,area});
  expect(line,area).toContain("nothing to collect and nothing created");
 }
 for(const id of absent)expect(present(id),id).toBe(false);
}));

test("gc of a partly populated root collects only the images that exist",async()=>{
 await repository.prepare("diagnostics");
 return repository.invoke(async original=>{
 const control=createIssuedResourceControlV1(original,"cache:existing-only-partial",0);
 expect(repositoryPartitionBornV1(repository.root,"diagnostics")).toBe(true);
 expect(await withExistingRepositoryCacheStoreV1(repository.root,"diagnostics",original,control,async store=>store.root)).toBe(repositoryCacheBudgetV1(repository.root).partitions.diagnostics.directory+"/m");
 expect(await withExistingBazelStorageV1(repository.root,original,control,async()=>"opened")).toBeUndefined();
 for(const id of absent)expect(present(id),id).toBe(false);
});
});
