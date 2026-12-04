import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import schema from "./scope-schema.json" with {type:"json"};
import cases from "./scope-cases.json" with {type:"json"};
import {scopedMountHeadroomV1,storageGateV1} from "../🟦️.ts";

test("compiler and stage forecasts apply to their own mounts",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 try { expect(validate(cases)).toBe(true); for(const row of cases){
  const compiler=scopedMountHeadroomV1("parent",row.host,row.host,[{device:"compiler",available:row.compiler}]),stage=scopedMountHeadroomV1("parent",row.host,row.host,[{device:"stage",available:row.stage}]);
  const admission=(headroom:number,predicted:number)=>storageGateV1({headroomBytes:headroom,predictedBytes:predicted,reserveBytes:row.reserve,running:[]}).admitted;
  const oracle=db.query("select min(?1,?2)>=?3+?4 as admitted");
  expect(admission(compiler,row.prediction)).toBe(row.compilerAdmitted);expect(Boolean((oracle.get(row.host,row.compiler,row.prediction,row.reserve) as {admitted:number}).admitted)).toBe(row.compilerAdmitted);
  expect(admission(stage,row.stagePrediction)).toBe(row.stageAdmitted);expect(Boolean((oracle.get(row.host,row.stage,row.stagePrediction,row.reserve) as {admitted:number}).admitted)).toBe(row.stageAdmitted);
 } expect(scopedMountHeadroomV1("shared",7000,10000,[{device:"shared",available:100},{device:"other",available:8000}])).toBe(7000); }finally{db.close();}
});


test("a run-root copy is not charged to a separate stage-cache mount",()=>{
 const run={device:"run",available:10000},cache={device:"cache",available:2200},floor=2048,copy=500,db=new Database(":memory:");
 try { const available=(mounts:readonly {device:string;available:number}[])=>scopedMountHeadroomV1("host",24576,24576,mounts);
  const actual=available([run,cache])>=floor && available([run])>=floor+copy;
  const independent=db.query("select min(?1,?2)>=?3 and ?1>=?3+?4 admitted").get(run.available,cache.available,floor,copy) as {admitted:number};
  expect(actual).toBe(true);expect(actual).toBe(Boolean(independent.admitted));
 } finally {db.close();}
});
