import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname,relative} from "node:path";
import fixture from "./xlsx-generated-roots.json" with {type:"json"};

test("scoped XLSX roots retain component factories and renderer owners",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export function scopedXlsxGeneratedRootsV1"),end=source.indexOf("\n}\n",start)+2;
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end).replace("export function","function")),select=new Function("relative","dirname",code+";return scopedXlsxGeneratedRootsV1;")(relative,dirname),db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const selected=new Set(row.mode==="missing"?fixture.selected.slice(1):fixture.selected),plan={passes:[{packages:(row.mode==="incomplete"?fixture.components.slice(1):fixture.components).map(manifest=>({manifest:"/live/"+manifest}))}],jobs:row.mode==="jobs"?[1]:[],stageAfter:row.mode==="stage"?{a:[1]}:{}},renderers=row.mode==="empty"?[]:fixture.renderers.map(manifest=>({manifest}));
  const actual=select("/live",selected,plan,renderers),oracle=(db.query("select ?='exact' ok").get(row.mode) as {ok:number}).ok;
  expect(Boolean(actual)).toBe(row.accept);expect(Boolean(actual)).toBe(Boolean(oracle));
  if(actual)expect(actual).toEqual([...fixture.components,...fixture.renderers].map(dirname));
 }}finally{db.close();}
});
