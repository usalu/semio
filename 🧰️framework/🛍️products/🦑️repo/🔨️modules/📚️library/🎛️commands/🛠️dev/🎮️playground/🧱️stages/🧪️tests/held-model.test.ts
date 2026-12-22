import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import cases from "./held-model.json";
import schema from "../🧬️schema/🔣️.json";
import {admitHeldModelSourceV1} from "../📸️source-cut.ts";
import {runPlaygroundStageV1 as runStageClient} from "../🟦️.ts";
import {runPlaygroundStageV1 as runStageHandler} from "../🏭️handlers/🟦️.ts";

test("held model source requires the exact issued selection and sealed source",async()=>{
 const digest="a".repeat(64),other="b".repeat(64),argv=["dev","mcp","build","os","--model","note","--source-digest",digest],cut={root:"/snap",sha256:digest},validate=new Ajv({strict:false}).compile(schema.definitions.Request);
 expect(validate({version:1,stage:"model-passes",workspace:"/live",sourceCut:cut})).toBe(true);
 expect(validate({version:1,stage:"model-passes",workspace:"/live",sourceCut:{...cut,sha256:"short"}})).toBe(false);
 expect(validate({version:1,stage:"model-passes",workspace:"/live",sourceCut:{...cut,extra:true}})).toBe(false);
 using db=new Database(":memory:");
 for(const row of cases.cases){
  const actual=await admitHeldModelSourceV1({workspace:"/live",argv:row.request==="same"?argv:[...argv.slice(0,7),other],pluginIds:new Set([row.selection==="same"?"note":"other"]),mode:"prototype",facet:"model",sourceCut:cut},async()=>({root:"/snap",origin:"/live",digest:row.source==="same"?digest:other})).then(()=>true,()=>false);
  const oracle=db.query("select ?1=?2 and ?3=?4 and ?5=?6 as allowed").get(row.source,"same",row.request,"same",row.selection,"same") as {allowed:number};expect(actual,row.id).toBe(row.allowed);expect(actual).toBe(Boolean(oracle.allowed));
 }
});

test("the actual stage boundary rejects malformed or unrelated held sources",async()=>{
 const cut={root:"/snap",sha256:"a".repeat(64)};
 await expect(runStageClient("/live","model-passes",{profile:"prototype",facet:"model",generated:[],passes:[],sourceCut:{...cut,sha256:"short"}})).rejects.toThrow();
 await expect(runStageHandler({version:1,stage:"catalog",workspace:"/live",sourceCut:cut})).rejects.toThrow();
});
