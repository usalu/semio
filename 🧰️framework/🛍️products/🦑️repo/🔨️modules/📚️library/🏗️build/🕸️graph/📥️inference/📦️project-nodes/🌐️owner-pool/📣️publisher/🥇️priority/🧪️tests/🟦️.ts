import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {ownerPoolWaveOrderV1} from "../../../🟦️.ts";
import {ownerWavePriorityV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("the priority of a wave says who waits for it, not how the read behaves on its own machine",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){
  const {priority}=db.query("SELECT CASE WHEN ?2 OR coalesce(json_extract(?1,'$.SEMIO_GRAPH_BACKGROUND'),'')<>'1' OR coalesce(json_extract(?1,'$.SEMIO_GRAPH_OWNER_WAVE'),'')='waited' THEN 0 ELSE 1 END AS priority").get(JSON.stringify(row.environment),row.admitted?1:0) as {priority:number};
  expect(ownerWavePriorityV1(row.environment,row.admitted),row.name).toBe(row.priority as 0|1);expect(priority,row.name).toBe(row.priority);
 }}finally{db.close();}
});

test("the newest wave of the graph server is served before older waves of commands that no child of this machine works on",()=>{
 const server={id:"server",priority:ownerWavePriorityV1({SEMIO_GRAPH_BACKGROUND:"1",SEMIO_GRAPH_OWNER_WAVE:"waited"},false),children:0,createdMs:300},older={id:"older",priority:0,children:0,createdMs:100},busy={id:"busy",priority:0,children:2,createdMs:400},idle={id:"idle",priority:1,children:0,createdMs:500};
 expect([idle,busy,older,server].sort(ownerPoolWaveOrderV1).map(row=>row.id)).toEqual(["server","older","busy","idle"]);
});

test("the reader publishes with this priority",()=>{
 expect(readFileSync(new URL("../../../../🟨️.mjs",import.meta.url),"utf8")).toContain("priority:publisher.ownerWavePriorityV1(process.env,");
});
