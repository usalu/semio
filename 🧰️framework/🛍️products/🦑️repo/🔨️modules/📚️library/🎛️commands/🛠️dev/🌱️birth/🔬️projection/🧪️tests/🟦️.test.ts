import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {workspaceProjectionRecordV1} from "../🟦️.ts";
import rows from "./vectors.json" with {type:"json"};
test("workspace projection reports only the registered frontend",()=>{const db=new Database(":memory:");try{for(const row of rows){let actual=true;try{const record=workspaceProjectionRecordV1({SEMIO_BROWSER_PROJECTION_CHALLENGE:row.challenge,SEMIO_TOOL_REPO:row.repo,SEMIO_NATIVE_SOURCE_MATERIALIZER:row.materializer},row.resolved);expect(record.pid).toBe(process.pid)}catch{actual=false}const oracle=Boolean((db.query("select length(?1)=64 and ?1 not glob '*[^a-f0-9]*' and length(?2)>0 and ?2=?3 and ?2=?4 as ok").get(row.challenge,row.repo,row.materializer,row.resolved) as {ok:number}).ok);expect(actual,row.name).toBe(row.accepted);expect(actual,row.name).toBe(oracle)}}finally{db.close()}});
