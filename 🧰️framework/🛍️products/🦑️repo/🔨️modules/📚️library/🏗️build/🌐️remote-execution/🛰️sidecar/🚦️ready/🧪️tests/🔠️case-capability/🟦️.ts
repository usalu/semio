import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import cases from "./🔣️.json" with {type:"json"};
import schema from "./schema.json" with {type:"json"};
import directory from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json" with {type:"json"};
import {readyCaseCapabilityRefusalV1,readyFailureAppliesV1,readyDecideV1} from "../../🟦️.ts";

test("owned case refusal evidence agrees with the neutral fixture and SQLite",()=>{
 expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");try{for(const row of cases.cases){expect(readyCaseCapabilityRefusalV1(row.lines)).toBe(row.matched);const oracle=db.query(`select exists(select 1 from json_each(?1) as l where case when l.value like '[DATA] Fault detail / Fehlerdetail %' then case when json_valid(substr(l.value,45)) then exists(select 1 from json_each(substr(l.value,45)) as r where json_extract(r.value,'$.message')=?2) else 0 end when l.value like 'Internal error: %' then l.value = 'Internal error: '||?2||' (reference '||substr(l.value,-9,8)||')' and substr(l.value,-9,8) not glob '*[^0-9a-f]*' else 0 end) matched`).get(JSON.stringify(row.lines),directory.definitions.Protocol.const.refusals.caseInsensitive) as {matched:number};expect(Number(row.matched)).toBe(oracle.matched);}}finally{db.close();}
});
test("case capability backoff survives only same-stage source churn and expires normally",()=>{
 const failure={digest:"old",stage:"native",code:"case-capability" as const,nextAttemptMs:100};
 expect(readyFailureAppliesV1(failure,"new","native")).toBe(true);
 expect(readyFailureAppliesV1(failure,"new","tools")).toBe(false);
 const input={server:false,digest:"new",stages:[{name:"native",digest:"new"}],done:{},marker:false,repo:true,human:false,lease:"free" as const,inflight:null,memoryOk:true,failure,now:1};
 expect(readyDecideV1(input).action).toBe("backoff");
 expect(readyDecideV1({...input,now:100}).action).toBe("run");
 expect(readyDecideV1({...input,failure:null}).action).toBe("run");
});
