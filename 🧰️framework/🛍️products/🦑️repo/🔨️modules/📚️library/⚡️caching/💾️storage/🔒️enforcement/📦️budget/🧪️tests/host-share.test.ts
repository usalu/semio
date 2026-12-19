import {afterEach,expect,test} from "bun:test";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {repositoryStrictStorageV1} from "../../🟦️.ts";
import {repositoryCacheBudgetV1,requireRepositoryPartitionFitsHostV1} from "../🟦️.ts";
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
