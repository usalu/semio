import {Database} from "bun:sqlite";
import assert from "node:assert/strict";
import fixture from "./wand-cadence.fixture.json";

const db=new Database(":memory:");
for(const row of fixture.cases){
 let progress=0,terminal=false;const actual:string[]=[];
 for(const step of row.steps){
  if(terminal)throw Error("step after terminal");
  if(step.kind==="cancel"||step.kind==="complete"){actual.push(step.kind+":"+progress);terminal=true;continue}
  if(step.kind==="pending"||step.kind==="replay"){actual.push(step.kind+":"+("preview" in step?step.preview:""));continue}
  progress++;if("preview" in step)actual.push("preview:"+step.preview);
  if(progress%row.progress===0&&progress%row.checkpoint!==0)actual.push("progress:"+progress);
  if(progress%row.checkpoint===0)actual.push("checkpoint:"+progress);
 }
 assert.deepEqual(actual,row.expected);
 const encoded=JSON.stringify(row.steps),sql=`WITH input AS (SELECT CAST(key AS INTEGER) AS seq,json_extract(value,'$.kind') AS kind,json_extract(value,'$.preview') AS preview FROM json_each(?)), numbered AS (SELECT *,sum(kind='progress') OVER (ORDER BY seq) AS n FROM input), events AS (SELECT seq,0 AS priority,'preview:'||preview AS event FROM numbered WHERE kind='progress' AND preview IS NOT NULL UNION ALL SELECT seq,1,'progress:'||n FROM numbered WHERE kind='progress' AND n%?=0 AND n%?<>0 UNION ALL SELECT seq,2,'checkpoint:'||n FROM numbered WHERE kind='progress' AND n%?=0 UNION ALL SELECT seq,3,kind||':'||coalesce(preview,'') FROM numbered WHERE kind IN ('pending','replay') UNION ALL SELECT seq,4,kind||':'||n FROM numbered WHERE kind IN ('cancel','complete')) SELECT event FROM events ORDER BY seq,priority`;
 const independent=db.query(sql).all(encoded,row.progress,row.checkpoint,row.checkpoint) as {event:string}[];
 assert.deepEqual(independent.map(x=>x.event),row.expected);
}
db.close();console.log("cadence fixture and SQLite oracle passed");
