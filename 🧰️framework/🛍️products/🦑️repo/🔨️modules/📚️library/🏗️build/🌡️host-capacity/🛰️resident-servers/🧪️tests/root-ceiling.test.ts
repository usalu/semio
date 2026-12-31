import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readHostCapacityPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {residentRootLineageV1,residentRootReservationV1,type ResidentServerTableV1} from "../🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import cases from "./root-ceiling.json" with {type:"json"};

test("measured resident root uses the authored optional phase ceiling",()=>{
 const base=readHostCapacityPolicyV1(buildPolicy.hostCapacity),{maximumPhaseMegabytes:_,...estimates}=base.estimates,policy={...base,estimates:{...estimates,minimumSamples:1,marginBasisPoints:0,minimumMegabytes:128}};
 const table:ResidentServerTableV1={version:1,rows:[{segments:["dev","example"],priorMegabytes:256}],learning:{stepMegabytes:64},level:{marginMegabytes:0},messages:{en:{background:""},de:{background:""}}};
 const args=["dev","example"],lineage=residentRootLineageV1(args),store={version:1 as const,classes:{[lineage.at(-1)!]:{samples:[{atMs:1000,ratioBasisPoints:10000,activeMilliseconds:1000,peakMegabytes:1000}]}}};
 expect(new Ajv().validate({type:"array",items:{type:"object",required:["cap","expected"],properties:{cap:{type:["integer","null"]},expected:{type:"integer"}}}},cases)).toBe(true);
 const db=new Database(":memory:");try{for(const row of cases){const selected={...policy,estimates:{...policy.estimates,...row.cap===null?{}:{maximumPhaseMegabytes:row.cap}}};const oracle=db.query("select min(coalesce(?1, 9223372036854775807), max(256,128, ((1000 + 63) / 64) * 64)) as result").get(row.cap) as {result:number};expect(oracle.result).toBe(row.expected);expect(residentRootReservationV1(args,selected,store,1000,table)).toBe(oracle.result);}expect(residentRootReservationV1(args,policy,{version:1,classes:{}},1000,table)).toBe(256);}finally{db.close();}
});
