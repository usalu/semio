import {test} from "node:test";
import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import fixture from "./bim-export-navigation.json" with {type:"json"};
import {openBcfExportV1,openPdfExportV1,checkViewerAfterExportV1} from "./bim-export-navigation.mjs";

test("export navigation reveals the owning panel and invokes the exact command",async()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){
  const actions=[];const locator=(name,visible=true)=>({isVisible:async()=>visible,waitFor:async()=>{},click:async()=>actions.push(name),first(){return this;}});
  const page={getByRole:(_role,{name})=>locator(name==="Issues"?"issues":name,row.initial),getByText:()=>locator("inspection"),locator:selector=>locator(selector.includes("category.transfer")?"transfer":"command",selector.includes("exportSheets")?false:row.initial)};
  const clickCommand=async(_page,verb)=>{actions.push(verb);return "ok"};
  if(row.kind==="bcf")await openBcfExportV1(page);else await openPdfExportV1(page,clickCommand);
  assert.deepEqual(actions,row.actions);
  assert.equal(Boolean(db.query("select ?1='bcf' and ?2=0 or ?1='pdf' and ?2=0 as reveal").get(row.kind,Number(row.initial)).reveal),actions.includes(row.kind==="bcf"?"inspection":"command"));
 }}finally{db.close();}
});

test("explicit isolated formats omit the redundant viewer",()=>{for(const row of fixture.viewer)assert.equal(checkViewerAfterExportV1(row.format),row.viewer)});
