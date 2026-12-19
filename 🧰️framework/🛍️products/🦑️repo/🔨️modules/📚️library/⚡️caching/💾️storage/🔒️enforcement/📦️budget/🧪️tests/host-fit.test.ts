import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {repositoryStrictStorageV1} from "../../🟦️.ts";
import {repositoryCacheBudgetV1,requireRepositoryPartitionFitsHostV1} from "../🟦️.ts";
import {hostFitCapacityV1,hostFreeForSizingV1,pinHostFreeBytesForSizingV1,pinVolumeBytesForSizingV1,ImageDegradedErrorV1} from "../📐️elastic/🟦️.ts";
import {repositoryHostFloorBytesV1} from "../🛡️floor/🟦️.ts";
import {hostCommitmentChargeBytesV1,requireHostCommitmentRoomV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🌍️host-ledger/🟦️.ts";
import {nativeImageCommitmentReserveBytesV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import fixture from "./host-fit.json" with {type:"json"};
import elasticOracle from "../📐️elastic/🧪️tests/📄️oracle.json" with {type:"json"};

const MIB=1048576,placement="SEMIO_RUST_PARTITION_DIRECTORY",previous=process.env[placement],containerUuid="5100bd22-272b-4c44-82ca-9bb4a7c84a33";
const oracle=spawnSync("python3",["-I",fileURLToPath(new URL("./host-fit.py",import.meta.url)),process.platform],{input:readFileSync(new URL("./host-fit.json",import.meta.url)),encoding:"utf8"}).stdout.trim().split("\n").map(line=>JSON.parse(line) as {floorBytes:number;reserveBytes:number;rustBytes:number;rustDegraded:boolean;parentAdmitted:boolean});
afterEach(()=>{pinHostFreeBytesForSizingV1(undefined);pinVolumeBytesForSizingV1(undefined);if(previous===undefined)delete process.env[placement];else process.env[placement]=previous;});
const workspace=async(_prefix:string)=>(await privateRepositoryWorkspaceV1()).root;
const refusal=(run:()=>void):unknown=>{try{run();}catch(error){return error;}return undefined;};

test("the host floor, the reserve, the unborn compiler image, the up-front refusal and the parent admission of a 256 GB worker, a low-space worker and a 1 TB server equal the independent oracle",async()=>{
 delete process.env[placement];
 expect(oracle.length).toBe(fixture.cases.length);
 for(const [index,row] of fixture.cases.entries()){
  const expected=oracle[index]!,root=await workspace("fit-");
  pinHostFreeBytesForSizingV1(row.freeBytes);pinVolumeBytesForSizingV1(row.volumeBytes);
  expect(repositoryHostFloorBytesV1(row.volumeBytes),row.name).toBe(expected.floorBytes);
  expect(nativeImageCommitmentReserveBytesV1(row.volumeBytes),row.name).toBe(expected.reserveBytes);
  const budget=repositoryCacheBudgetV1(root),strict=repositoryStrictStorageV1(root);
  expect(budget.partitions.rust.capacityBytes,row.name).toBe(expected.rustBytes);
  expect(strict.capacityBytes,row.name).toBe(expected.rustBytes);
  expect(budget.partitions.rust.capacityBytes%MIB,row.name).toBe(0);
  for(const partition of Object.values(budget.partitions))expect(partition.capacityBytes,row.name).toBeLessThanOrEqual(Math.max(row.freeBytes-64*MIB,64*MIB));
  const fit=refusal(()=>requireRepositoryPartitionFitsHostV1(root,"rust"));
  expect(fit instanceof ImageDegradedErrorV1,row.name).toBe(expected.rustDegraded);if(!expected.rustDegraded)expect(fit,row.name).toBeUndefined();
  const sibling=refusal(()=>requireRepositoryPartitionFitsHostV1(root,"diagnostics"));
  if(sibling!==undefined)expect((sibling as {partition?:string}).partition,row.name).not.toBe("rust");
  const room=refusal(()=>requireHostCommitmentRoomV1({containerUuid,heldBytes:row.heldBytes,rows:[]},{containerUuid,volumeBytes:row.volumeBytes,availableBytes:row.freeBytes,minimumFreeBytes:repositoryHostFloorBytesV1(row.volumeBytes)},hostCommitmentChargeBytesV1(row.parentBytes)));
  expect(room===undefined,row.name).toBe(expected.parentAdmitted);
 }
});

test("an image the host cannot hold is cut to the free bytes less the initial extent, and a born image is never cut",()=>{
 const GiB=2**30;
 for(const row of elasticOracle.fit)expect(hostFitCapacityV1(row.capacity,row.hostFree),JSON.stringify(row)).toBe(row.expected);
 expect(hostFitCapacityV1(96*GiB,15*GiB)).toBe(15*GiB-64*MIB);
 expect(hostFitCapacityV1(24*GiB,100*GiB)).toBe(24*GiB);
 expect(hostFitCapacityV1(2*GiB,0)).toBe(64*MIB);
 expect(hostFitCapacityV1(40*MIB,GiB)).toBe(40*MIB);
 expect(hostFitCapacityV1(24*GiB,24*GiB+64*MIB)).toBe(24*GiB);
 expect(hostFitCapacityV1(24*GiB,24*GiB+MIB)).toBe(24*GiB-63*MIB);
});

test("the free bytes of an image that is not born yet are measured through the nearest existing ancestor, so a checkout without .cache/b is sized from its host and not from its declaration",async()=>{
 const root=(await workspace("nearest-")).replace(/\/$/u,"");
 const host=hostFreeForSizingV1(join(root,"absent","deeper","r"));
 expect(host).toBeDefined();expect(host!.availableBytes).toBeGreaterThan(0);
 delete process.env[placement];
 const budget=repositoryCacheBudgetV1(root);
 expect(budget.partitions.rust.capacityBytes).toBeLessThanOrEqual(Math.max(host!.availableBytes,70*MIB));
});
