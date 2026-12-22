import {afterEach,expect,test} from "bun:test";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {requireRepositoryPartitionFitsHostV1} from "../🟦️.ts";
import {ImageDegradedErrorV1,pinHostFreeBytesForSizingV1,withImageDegradedDirectLaneV1} from "../📐️elastic/🟦️.ts";
import fixture from "./degraded-lane.json" with {type:"json"};

const GIB=1073741824,placement="SEMIO_RUST_PARTITION_DIRECTORY",previous=process.env[placement];
afterEach(()=>{pinHostFreeBytesForSizingV1(undefined);if(previous===undefined)delete process.env[placement];else process.env[placement]=previous;});

test("a host that cannot spare the unborn image continues on the direct lane with one bilingual notice, never creating the image",async()=>{
 delete process.env[placement];
 for(const row of fixture.cases){
  const root=(await privateRepositoryWorkspaceV1()).root,lines:string[]=[],noticed=new Set<string>(),calls:string[]=[];
  pinHostFreeBytesForSizingV1(row.hostFreeGiB*GIB);
  const run=()=>withImageDegradedDirectLaneV1(async()=>{calls.push("backed");requireRepositoryPartitionFitsHostV1(root,"rust");return "backed";},async()=>{calls.push("direct");return "direct";},line=>lines.push(line),noticed);
  for(let attempt=0;attempt<2;attempt++)expect(await run(),row.name).toBe(row.lane);
  expect(calls,row.name).toEqual(row.lane==="direct"?["backed","direct","backed","direct"]:["backed","backed"]);
  expect(lines.length,row.name).toBe(row.lane==="direct"?1:0);
  if(row.lane==="direct"){expect(lines[0],row.name).toContain("cannot spare");expect(lines[0],row.name).toContain("nicht entbehren");expect(lines[0],row.name).toContain(" / ");}
 }
});

test("every other error propagates and the direct lane is never entered",async()=>{
 const boom=new Error("boom");let direct=0;
 await expect(withImageDegradedDirectLaneV1(async()=>{throw boom;},async()=>{direct++;return 1;},()=>{},new Set())).rejects.toBe(boom);
 expect(direct).toBe(0);
 const degraded=new ImageDegradedErrorV1("rust",8*GIB,GIB);
 await expect(withImageDegradedDirectLaneV1(async()=>{throw degraded;},async()=>{throw boom;},()=>{},new Set())).rejects.toBe(boom);
});
