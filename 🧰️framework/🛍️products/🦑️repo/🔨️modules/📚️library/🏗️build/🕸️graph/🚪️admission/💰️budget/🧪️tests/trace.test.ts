import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {closeBuildOwnerAdmissionV1} from "../../🟦️.ts";
import {refuseOverBudgetV1, verdictFromTraceV1} from "../🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import admissionSchema from "../../../../🧬️schema/🚪️admission.json" with {type:"json"};
import fixture from "./trace.json" with {type:"json"};

test("refusal samples bounded first-admitting file edges through the live walk", async () => {
 const db=new Database(":memory:");
 db.run("CREATE TABLE paths (path TEXT NOT NULL)");
 for(const path of fixture.expectedFirst)db.run("INSERT INTO paths VALUES (?)",[path]);
 const expected=db.query("SELECT DISTINCT path FROM paths ORDER BY path COLLATE BINARY LIMIT 5").all().map(row=>(row as {path:string}).path);db.close();
 const registry={version:1 as const,owners:fixture.owners.map(name=>({name,root:name,manifest:name+"/📋️project.json",packages:[]})),catalogProviders:[]};
 const inspect=async(owner:{name:string})=>({project:{name:owner.name,targets:{build:{dependsOn:owner.name==="app"?["task:build"]:[]}}},files:owner.name==="app"?fixture.files:[],dependencies:[]});
 let trace:any;
 const refused=await closeBuildOwnerAdmissionV1({kind:"tasks",tasks:[{project:"app",target:"build"}]},registry,inspect,undefined,undefined,undefined,undefined,{limit:1,refuse:row=>{trace=row;throw refuseOverBudgetV1(verdictFromTraceV1("app:build",row,1));}}).catch(error=>error);
 expect(refused.code,String(refused.stack)).toBe("scope-budget-exceeded");
 expect(validateJsonSchemaSubset({$defs:admissionSchema.$defs,$ref:"#/$defs/ownerClosureTrace"},trace)).toEqual([]);
 expect(trace.kinds).toEqual({selection:1,file:8,task:1});
 expect(trace.top.find((row:any)=>row.owner==="app").via).toEqual(expected);
 expect(refused.verdict.heavy.find((row:any)=>row.owner==="app").via).toEqual(expected);
 for(const path of expected)expect(refused.message).toContain(path);
 expect(refused.message).not.toContain("b/later.ts");
 expect(refused.message).not.toContain("0unsafe/../private");
 expect(trace.top.find((row:any)=>row.owner==="selection").via).toEqual([]);
});
