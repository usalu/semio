import "./🟦️overview.ts";
import "./🟦️hourly.ts";
import "./🟦️pv.ts";
import "./🟦️bridges.ts";
import "./🟦️type5.ts";
import "./🟦️symbolic.ts";
/** 🧪️ Contract: every Norm standard route of a served Play instance loads, draws geometry, round-trips the fixture picker with acknowledged example commits, runs without runtime fault or failed request and mounts its pane. The EN 1992 remedy applies and undoes. The browser part runs against `PLAYWRIGHT_BASE_URL`.
 * @see ../🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import table from "../🧫️fixtures/🔣️.json" with {type:"json"};
import isoLayout from "../../../🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🖐️handcrafted/🔣️.json" with {type:"json"};
import vdiLayout from "../../../🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🖐️handcrafted/🔣️.json" with {type:"json"};
import {NORM_ROUTE_POLICY_V1 as policy,failedRemedyChecksV1,failedRouteChecksV1,untranslatedTextsV1,type NormRemedyEvidenceV1,type NormRouteEvidenceV1} from "../⚖️verdict/🟦️.ts";
import {normRouteBaseUrlV1,normRouteChromiumV1,probeNormRemedyV1,probeNormRouteV1,selectNormRoutesV1} from "../🏃️driver/🟦️.ts";

const ajv=new Ajv({strict:false,allowUnionTypes:true}),closed=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/"+name});
const STANDARDS=["din4108","din16798","din18599","en1990","en1991","en1992","en1993","en1994","en1995","en1996","en1997","en1998","en1999","iso16757","vdi3805"];

test("the case table satisfies the closed schema and names the 15 standards exactly once",()=>{
 const check=closed("Table");
 expect(check(table),JSON.stringify(check.errors)).toBe(true);
 expect(table.routes.map(row=>row.id).sort()).toEqual([...STANDARDS].sort());
 for(const row of table.routes)expect([...row.checks].sort(),row.id).toEqual([...policy.checks].sort());
 expect(table.routes.find(row=>row.id===table.remedy.id)?.viewportMode).toBe(table.remedy.viewportMode);
});

test("catalogue routes select their declared viewport mode before drawing",()=>{
 for(const [id,layout] of [["iso16757",isoLayout],["vdi3805",vdiLayout]] as const){
  const row=table.routes.find(candidate=>candidate.id===id)!,chosen=layout.modes.find(mode=>mode.id===row.viewportMode),initial=layout.modes.find(mode=>mode.id===layout.defaultMode)!;
  expect(initial.windows,id).not.toContain("viewport");
  expect(chosen,id).toBeDefined();
  expect(chosen!.windows,id).toContain("viewport");
  expect(chosen!.label.en,id).toBeTruthy();expect(chosen!.label.de,id).toBeTruthy();
 }
});

test("every synthetic evidence row receives the verdict of the table",()=>{
 for(const row of table.verdicts){
  const route=table.routes.find(candidate=>candidate.id===row.evidence.id)!;
  expect(failedRouteChecksV1(row.evidence as NormRouteEvidenceV1,route,policy,("english" in row?row.english:undefined) as NormRouteEvidenceV1|undefined),row.id).toEqual([...row.failed].sort((left,right)=>policy.checks.indexOf(left)-policy.checks.indexOf(right)));
 }
 for(const row of table.remedyVerdicts)expect(failedRemedyChecksV1(row.evidence as NormRemedyEvidenceV1),row.id).toEqual(row.failed);
});

test("the independent Python oracle agrees with the table",()=>{
 const result=spawnSync("python3",["-I",join(import.meta.dir,"..","🐍️.py")],{encoding:"utf8"});
 expect(result.stderr).toBe("");expect(result.stdout).toContain(" 0 mismatches");expect(result.status).toBe(0);
});

test("route selection follows NORM_ROUTE_IDS and refuses unknown ids",()=>{
 expect(selectNormRoutesV1(table.routes,{}).length).toBe(15);
 expect(selectNormRoutesV1(table.routes,{NORM_ROUTE_IDS:"en1992, din4108"}).map(row=>row.id)).toEqual(["din4108","en1992"]);
 expect(()=>selectNormRoutesV1(table.routes,{NORM_ROUTE_IDS:"en0000"})).toThrow("Unknown Norm routes");
});

const origin=normRouteBaseUrlV1(),served=origin===undefined?test.skip:test;
const TIMEOUT=2*(policy.shellWaitMs+4*policy.pickerWaitMs+60_000);
const selected=selectNormRoutesV1(table.routes);

for(const row of selected){
 served(`the ${row.id} route loads, draws, round-trips its fixture picker, runs fault free, mounts its pane and shows no missing translation in ${table.locales.join(" and ")}`,async()=>{
  const english:{evidence?:NormRouteEvidenceV1}={};
  const browser=await normRouteChromiumV1().launch({args:[...policy.launchArgs]});
  try{
   for(const locale of table.locales){
    const evidence=await probeNormRouteV1({browser,origin:origin!,row,locale});
    if(locale==="en")english.evidence=evidence;
    expect(failedRouteChecksV1(evidence,row,policy,english.evidence),`${locale}: ${JSON.stringify({...evidence,texts:undefined,untranslated:untranslatedTextsV1(evidence,row,policy,english.evidence)})}`).toEqual([]);
   }
  }finally{await browser.close();}
 },TIMEOUT);
}

if(selected.some(row=>row.id===table.remedy.id))served("the EN 1992 remedy applies and undoes with exact utilization, status and geometry revisions",async()=>{
 const browser=await normRouteChromiumV1().launch({args:[...policy.launchArgs]});
 try{
  const evidence=await probeNormRemedyV1({browser,origin:origin!,remedy:table.remedy});
  expect(failedRemedyChecksV1(evidence),JSON.stringify(evidence)).toEqual([]);
 }finally{await browser.close();}
},TIMEOUT);
