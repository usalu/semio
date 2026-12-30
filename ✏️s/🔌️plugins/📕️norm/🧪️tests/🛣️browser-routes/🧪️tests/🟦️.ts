import "./🟦️overview.ts";
import "./🟦️hourly.ts";
import "./🟦️envelope-airflow.ts";
import "./🟦️pv.ts";
import "./🟦️wind.ts";
import "./🟦️occupancy.ts";
import "./🟦️bridges.ts";
import "./🟦️facade-daylight.ts";
import "./🟦️type5.ts";
import "./🟦️symbolic.ts";
import "./🟦️ifc-geometry.ts";
import "./🟦️selection.ts";
import "./🟦️features.ts";
import "./🟦️terminal-fault.ts";
import "./🟦️draft-readiness.test.ts";
import "./🟦️route-selection.test.ts";
/** 🧪️ Contract: every Norm standard route of a served Play instance loads, draws geometry, round-trips the fixture picker with acknowledged example commits, runs without runtime fault or failed request and mounts its pane. The EN 1992 remedy applies and undoes. The browser part runs against `PLAYWRIGHT_BASE_URL`.
 * @see ../🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {EventEmitter} from "node:events";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import table from "../🧫️fixtures/🔣️.json" with {type:"json"};
import isoLayout from "../../../🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🖐️handcrafted/🔣️.json" with {type:"json"};
import vdiLayout from "../../../🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🖐️handcrafted/🔣️.json" with {type:"json"};
import {NORM_ROUTE_POLICY_V1 as policy,failedRemedyChecksV1,failedRouteChecksV1,untranslatedTextsV1,type NormRemedyEvidenceV1,type NormRouteEvidenceV1} from "../⚖️verdict/🟦️.ts";
import type {Browser, Page, Route} from "playwright";
import releaseRoutes from "../🧫️fixtures/published-assets.json" with {type:"json"};
import {normRouteBaseUrlV1,normRouteChromiumV1,openNormRoutePageV1,probeNormRemedyV1,probeNormRouteV1,selectNormRoutesV1,watchRouteV1} from "../🏃️driver/🟦️.ts";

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
 const result=spawnSync("python3",["-I","-B",join(import.meta.dir,"..","🐍️.py")],{encoding:"utf8"});
 expect(result.stderr).toBe("");expect(result.stdout).toContain(" 0 mismatches");expect(result.status).toBe(0);
});

test("the Norm browser uses held publication listeners and aborts unavailable assets", async () => {
 const requests: string[] = [];
 let installed: {pattern: RegExp; receive: (route: Route) => Promise<void>} | undefined;
 const page = {context: () => ({route: async (pattern: RegExp, receive: (route: Route) => Promise<void>) => { installed = {pattern,receive}; }}),close: async () => {}} as unknown as Page;
 const browser = {newPage: async () => page} as unknown as Browser;
 expect(await openNormRoutePageV1(browser, {locale:"de"}, {})).toBe(page);
 expect(installed).toBeUndefined();
 expect(await openNormRoutePageV1(browser, {locale:"de"}, {PLAY_E2E_RELEASE_ORIGINS:JSON.stringify(releaseRoutes.origins)})).toBe(page);
 const binding = installed!;
 const response = {dispose: async () => { requests.push("disposed"); }};
 const routeFor = (url: string, unavailable = false) => ({
  request: () => ({url: () => url}),
  fetch: async ({url}: {url: string}) => { requests.push(url); if (unavailable) throw Error("listener closed"); return response; },
  abort: async (cause: string) => { requests.push(cause); },
  fulfill: async ({response: passed}: {response: unknown}) => { expect(passed).toBe(response); requests.push("fulfilled"); },
 }) as unknown as Route;
 for (const [source, target] of releaseRoutes.requests) {
  expect(binding.pattern.test(source)).toBe(true);
  await binding.receive(routeFor(source));
  expect(requests.splice(0)).toEqual([target,"fulfilled","disposed"]);
 }
 expect(binding.pattern.test(releaseRoutes.unrelated)).toBe(false);
 await binding.receive(routeFor(releaseRoutes.unmapped));
 expect(requests.splice(0)).toEqual(["failed"]);
 const [source, target] = releaseRoutes.requests[0]!;
 await binding.receive(routeFor(source, true));
 expect(requests).toEqual([target,"failed"]);
});

test("hosted Norm diagnostics capture failed Play requests across held asset origins", async () => {
 expect(closed("PublishedAssets")(releaseRoutes)).toBe(true);
 const page = Object.assign(new EventEmitter(), {context: () => ({route: async () => {}})}) as unknown as Page & EventEmitter;
 const browser = {newPage: async () => page} as unknown as Browser;
 await openNormRoutePageV1(browser, {locale:"en"}, {PLAY_E2E_RELEASE_ORIGINS:JSON.stringify(releaseRoutes.origins)});
 const watch = watchRouteV1(page, "http://127.0.0.1:25100");
 for (const row of releaseRoutes.failures) {
  if ("status" in row) page.emit("response", {url: () => row.url, status: () => row.status});
  else page.emit("requestfailed", {url: () => row.url, failure: () => ({errorText:row.error})});
 }
 expect([...watch.failedRequests]).toEqual(releaseRoutes.failures.flatMap(row => row.expected ? [row.expected] : []));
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
