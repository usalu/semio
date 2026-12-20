import {afterEach,expect,test} from "bun:test";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {repositoryStrictStorageV1} from "../../🟦️.ts";
import {repositoryCacheBudgetV1,repositoryPartitionBaseDirectoryV1,repositoryPartitionCapacityV1,requireRepositoryPartitionFitsHostV1} from "../🟦️.ts";
import {mkdirSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {ImageDegradedErrorV1,pinHostFreeBytesForSizingV1} from "../📐️elastic/🟦️.ts";
import policy from "../🔣️policy.json" with {type:"json"};
import fixture from "./host-share.json" with {type:"json"};

const GIB=1073741824,placement="SEMIO_RUST_PARTITION_DIRECTORY",previous=process.env[placement];
afterEach(()=>{pinHostFreeBytesForSizingV1(undefined);if(previous===undefined)delete process.env[placement];else process.env[placement]=previous;});

test("unborn partitions are born within the host instead of at their declaration",async()=>{
 delete process.env[placement];
 expect(policy.partitions.rust.hostSharePercent).toBe(fixture.rust.hostSharePercent);
 expect(policy.partitions.rust.minimumBytes.darwin).toBe(fixture.rust.minimumGiB*GIB);
 expect(policy.partitions.rust.capacityBytes).toBe(fixture.rust.declaredGiB*GIB+1048576);
 for(const row of fixture.cases){
  const root=(await privateRepositoryWorkspaceV1()).root;
  pinHostFreeBytesForSizingV1(row.hostFreeGiB*GIB);
  const budget=repositoryCacheBudgetV1(root),rust=budget.partitions.rust.capacityBytes,strict=repositoryStrictStorageV1(root);
  if("degraded" in row){let thrown:unknown;try{requireRepositoryPartitionFitsHostV1(root,"rust");}catch(error){thrown=error;}expect(thrown,row.name).toBeInstanceOf(ImageDegradedErrorV1);expect(rust,row.name).toBe(fixture.rust.minimumGiB*GIB);continue;}
  if("rustGiB" in row)expect(rust,row.name).toBe((row as {rustGiB:number}).rustGiB*GIB);else expect(rust,row.name).toBeLessThanOrEqual((row as {rustAtMostGiB:number}).rustAtMostGiB*GIB);
  expect(strict.capacityBytes,row.name).toBe(rust);
  expect(strict.filesystemBytes,row.name).toBe(budget.partitions.rust.filesystemBytes);
  expect(rust%1048576,row.name).toBe(0);
  expect(rust,row.name).toBeLessThanOrEqual(row.hostFreeGiB*GIB);
 }
});

test("a pinned capacity that the budget schema refuses leaves the budget and the strict storage on the same declared capacity",async()=>{
 delete process.env[placement];
 pinHostFreeBytesForSizingV1(200*GIB);
 const root=(await privateRepositoryWorkspaceV1()).root,base=repositoryPartitionBaseDirectoryV1(root,"rust"),refused=policy.partitions.rust.capacityBytes+4*GIB;
 mkdirSync(base,{recursive:true});writeFileSync(join(base,"image.json"),JSON.stringify({maximumPhysicalBytes:refused}));
 try{
  const budget=repositoryCacheBudgetV1(root),strict=repositoryStrictStorageV1(root);
  expect(repositoryPartitionCapacityV1(root,"rust")).toBe(policy.partitions.rust.capacityBytes);
  expect(budget.partitions.rust.capacityBytes).toBe(policy.partitions.rust.capacityBytes);
  expect(strict.capacityBytes).toBe(budget.partitions.rust.capacityBytes);
  expect(strict.filesystemBytes).toBe(budget.partitions.rust.filesystemBytes);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the strict storage takes the one capacity sample of the budget instead of sampling the host a second time",async()=>{
 delete process.env[placement];
 pinHostFreeBytesForSizingV1(56*GIB);
 const root=(await privateRepositoryWorkspaceV1()).root,budget=repositoryCacheBudgetV1(root),handed=budget.partitions.rust.capacityBytes-4*GIB;
 expect(repositoryStrictStorageV1(root,handed).capacityBytes).toBe(handed);
 expect(repositoryStrictStorageV1(root,handed).filesystemBytes).toBe(handed-1048576);
 expect(repositoryStrictStorageV1(root).capacityBytes).toBe(budget.partitions.rust.capacityBytes);
});
