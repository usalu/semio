import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import rows from "./hub-retained-execution.json" with {type:"json"};
import {retainedHubChildRequiredV1,withPairedRetainedHubSourcesV1} from "../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🟦️.ts";

test("paired source and scheduler stay with the issued tool owner",()=>{
 const db=new Database(":memory:");try{for(const row of rows.cases){const request={...(row.source?{sourceCut:true as const,sourceCutDigest:row.source}:{}),...(row.scheduler?{schedulerCutDigest:row.scheduler}:{})};const oracle=db.query("SELECT ?1 IS NOT NULL AND ?2 IS NULL AND NOT ?3 AS spawn").get(row.source,row.scheduler,Number(row.child)) as {spawn:number};expect(retainedHubChildRequiredV1(request,row.child),row.name).toBe(Boolean(oracle.spawn));expect(Boolean(oracle.spawn),row.name).toBe(row.spawn);}}finally{db.close();}
});

test("the issued tool nests the exact product and scheduler holdings",async()=>{
 const events:string[]=[],product="a".repeat(64),scheduler="b".repeat(64),root="/held/product",db=new Database(":memory:");
 try{const result=await withPairedRetainedHubSourcesV1(product,scheduler,{product:async(digest,run)=>{events.push("product:"+digest);return run(root);},scheduler:async(actual,digest,run)=>{events.push("scheduler:"+actual+":"+digest);return run();}},async actual=>{events.push("tool:"+actual);return "built";});
 expect(result).toBe("built");const oracle=db.query("SELECT ?1 || ',' || ?2 || ',' || ?3 AS value").get("product:"+product,"scheduler:"+root+":"+scheduler,"tool:"+root) as {value:string};expect(events.join(",")).toBe(oracle.value);
 await expect(withPairedRetainedHubSourcesV1(product,"bad",{product:async(_d,run)=>run(root),scheduler:async(_r,_d,run)=>run()},async()=>"built")).rejects.toThrow();
 }finally{db.close();}
});
