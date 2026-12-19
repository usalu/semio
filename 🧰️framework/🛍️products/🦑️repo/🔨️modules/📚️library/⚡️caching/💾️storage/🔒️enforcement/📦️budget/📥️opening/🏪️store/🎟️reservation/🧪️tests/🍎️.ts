import{expect,test}from"bun:test";
import{join}from"node:path";
import{privateRepositoryWorkspaceV1}from"../../../../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import{repositoryCachePartitionNativeImageV1}from"../../../🟦️.ts";
import{openRepositoryCachePartitionV1}from"../../../♻️reset/🟦️.ts";
import{repositoryCacheBudgetV1}from"../../../../🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";

const repository=await privateRepositoryWorkspaceV1();
test.skipIf(process.platform!=="darwin")("dedicated State partition opens through its owned Native path",()=>repository.invoke(async invocation=>{await repository.requireIsolated();const control=createIssuedResourceControlV1(invocation,"test:state-partition-opening",100000),partition=await openRepositoryCachePartitionV1(repository.root,"state",control);try{const image=repositoryCachePartitionNativeImageV1(partition);expect(image.root).toBe(join(repositoryCacheBudgetV1(repository.root).partitions.state.directory,"m"));await image.recheck();}finally{await partition.close();}},{owner:"test:state-partition-opening",maximumElapsedMilliseconds:120000}),120000);
