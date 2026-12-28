import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import vectors from "./vectors.json" with {type:"json"};
import plans from "./plan.json" with {type:"json"};
import {isExactSiteTaskV1,isExactSitePlanV1} from "../🟦️.ts";

test("the scheduled site task is exact and release-only",()=>{
 const validator=new Ajv().compile({type:"object",additionalProperties:false,required:["project","target"],properties:{project:{const:"@semio-tech/framework-os-dev"},target:{const:"build-local-site-shooting-react-release"},configuration:{const:"release"}}});
 for(const row of vectors){expect(validator(row.task)).toBe(row.expected);expect(isExactSiteTaskV1("@semio-tech/framework-os-dev:build-local-site-shooting-react-release",row.task)).toBe(row.expected)}
});

test("the scheduled graph task retains its exact execution and arguments",()=>{
 const validator=new Ajv().compile({type:"object",additionalProperties:false,required:["exists","plannedArgs","actualArgs","plannedExecution","actualExecution","accepted"],properties:{exists:{type:"boolean"},plannedArgs:{type:"array",items:{type:"string"}},actualArgs:{type:"array",items:{type:"string"}},plannedExecution:{type:"object"},actualExecution:{type:"object"},accepted:{type:"boolean"}}});
 const db=new Database(":memory:");try{for(const row of plans){expect(validator(row)).toBe(true);const oracle=db.query("select ?1 and json(?2)=json(?3) and json(?4)=json(?5) as accepted").get(Number(row.exists),JSON.stringify(row.plannedArgs),JSON.stringify(row.actualArgs),JSON.stringify(row.plannedExecution),JSON.stringify(row.actualExecution)) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(isExactSitePlanV1(row.exists?{args:row.plannedArgs}:undefined,row.actualArgs,row.plannedExecution,row.actualExecution)).toBe(row.accepted)}}finally{db.close()}
});
