import { expect, test } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";
import cases from "./🔣️ancestor.json";
import authoring from "../../🧬️schema/📥️authoring.json";
import callerSchema from "../../🧬️schema/📥️caller.json";
import { readBuildGraphAncestorSelectionV1 } from "../🟦️.ts";

const root=process.cwd(), selection=["repo","cargo","--","check"];
const base={workspaceRoot:root,codeRoot:root,arguments:selection,selection,launches:[selection],tool:"nx",buildMode:"release",native:{artifactDirectory:root,transport:{maximumBytes:1024,maximumLines:10},child:{maximumElapsedMilliseconds:1000},network:{offline:true}}};
test("graph ancestor accepts only declared authoring or issued caller schemas",()=>{
 const ajv=new Ajv({strict:false}); const isAuthoring=ajv.compile(authoring),isCaller=ajv.compile(callerSchema);
 for(const row of cases){
  const properties=JSON.parse(JSON.stringify(row.properties),(_key,value)=>value==="$snapshot"?resolve(root,".cache","s","fixture-snapshot"):value==="$root"?root:value);
  const value={...base,...properties};
  expect(isAuthoring(value),row.name).toBe(row.schema==="authoring");
  expect(isCaller(value),row.name).toBe(row.schema!=="neither");
  if(row.accepted) expect(()=>readBuildGraphAncestorSelectionV1(root,value),row.name).not.toThrow();
  else expect(()=>readBuildGraphAncestorSelectionV1(root,value),row.name).toThrow("Original nested build caller authority required ("+row.reason+")");
 }
 const {tool,...authoredWithoutTool}=base; expect(isAuthoring(authoredWithoutTool)).toBe(true); expect(isCaller(authoredWithoutTool)).toBe(false); expect(()=>readBuildGraphAncestorSelectionV1(root,authoredWithoutTool)).not.toThrow();
 for(const value of [{...base,arguments:["repo","run","other:build"]},{...base,workspaceRoot:root+"-other"},{...base,launches:[["repo","run","other"]]},{...base,selection:["nx","cargo","--","check"]}]) expect(()=>readBuildGraphAncestorSelectionV1(root,value)).toThrow();
});
