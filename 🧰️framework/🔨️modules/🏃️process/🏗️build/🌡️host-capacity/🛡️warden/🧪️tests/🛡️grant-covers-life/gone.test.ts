import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {coveredUnadmittedWardenClaimsV1,type HostWardenRowV1,type HostWardenGrantV1} from "../../🟦️.ts";
import cases from "./gone.json" with {type:"json"};

test("gone or unknown process birth cannot release a wrapper reservation",()=>{
 const row=(pid:number,parent:number):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:380000,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command:"repo task"});
 const rows=[row(10,1),row(11,10)],grants:HostWardenGrantV1[]=[{id:"wrapper",pid:10,startMs:100,reservedMegabytes:1024,custody:"synthetic"},{id:"child",pid:11,startMs:200,reservedMegabytes:2048,custody:"explicit"}];
 const db=new Database(":memory:");try{for(const entry of cases){const observed=(pid:number):number|"gone"|"unknown"=>{const value=pid===10?entry.parent:entry.child;if(typeof value==="number"||value==="gone"||value==="unknown")return value;throw Error("Invalid birth fixture");};const expected=db.query("select ?1 = 100 and ?2 = 200 as release").get(entry.parent,entry.child) as {release:number};expect(Boolean(expected.release)).toBe(entry.release);expect(coveredUnadmittedWardenClaimsV1(rows,grants,1048576,observed)).toEqual(entry.release?[{pid:10,start:rows[0]!.start}]:[]);}}finally{db.close();}
});
