import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./physical-headroom.json" with {type:"json"};
import {boundedLaneGrowthVolumeV1} from "../📐️physical-headroom.ts";

test("growth admission uses the smaller physical and envelope headroom",()=>{
 using db=new Database(":memory:");
 for(const row of cases){const actual=boundedLaneGrowthVolumeV1({volumeBytes:100000000000,freeBytes:row.envelope},row.host);const oracle=db.query("select min(?1,?2) as value").get(row.envelope,row.host) as {value:number};expect(actual.freeBytes).toBe(row.expected);expect(actual.freeBytes).toBe(oracle.value);}
 expect(()=>boundedLaneGrowthVolumeV1({volumeBytes:1,freeBytes:1,unmeasured:true},1)).toThrow();expect(()=>boundedLaneGrowthVolumeV1({volumeBytes:1,freeBytes:1},NaN)).toThrow();
});
