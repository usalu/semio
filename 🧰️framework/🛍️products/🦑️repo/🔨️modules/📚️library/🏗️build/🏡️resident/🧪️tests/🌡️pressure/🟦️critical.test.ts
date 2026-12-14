import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️critical.json" with {type:"json"};
import {cgroupMeasuresV1,createPressureWatchV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🌡️pressure/🟨️.mjs";

test("macOS critical pressure must persist before the owned slice is stopped",()=>{const db=new Database(":memory:");try{for(const row of cases){let at=0;const watch=createPressureWatchV1({measures:()=>({freeBytes:8*1024**3,critical:row.levels[at]==="critical"}),now:()=>at*1000,policy:{fullAvg10Percent:20,throttleEventsPerSecond:50,freeFloorMegabytes:256,sustainedSeconds:30,criticalSeconds:5}});let first:number|null=null;for(at=0;at<row.levels.length;at++){const result=watch.sample();if(result.tripped&&first===null)first=at;}const oracle=db.query("SELECT CASE WHEN ?=1 THEN 5 ELSE NULL END AS trip").get(Number(row.levels.every(x=>x==="critical"))) as {trip:number|null};expect(first,row.name).toBe(row.trip);expect(first,row.name).toBe(oracle.trip);}}finally{db.close();}});

test("macOS sampling includes live kernel pressure without a cgroup",()=>{const sample=cgroupMeasuresV1({platform:"darwin",read:()=>{throw Error("no cgroup")},free:()=>123,level:()=>"critical"})();expect(sample).toEqual({freeBytes:123,critical:true});});
