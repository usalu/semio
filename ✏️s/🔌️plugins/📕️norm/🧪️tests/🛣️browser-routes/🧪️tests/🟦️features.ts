/** 🧪️ Contract: every Norm route proves open, edit, infer, export and undo in the served app; the rows come from the norms' mutation fixtures and outcome rows.
 * @see ../🧫️fixtures/🔣️features.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import selectors from "../../../⚖️compliance/🧭️spec-trace/🧪️tests/🔬️unit/🔣️selectors.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import table from "../🧫️fixtures/🔣️.json" with {type:"json"};
import features from "../🧫️fixtures/🔣️features.json" with {type:"json"};
import {NORM_ROUTE_POLICY_V1 as policy} from "../⚖️verdict/🟦️.ts";
import {normRouteBaseUrlV1,normRouteChromiumV1,openNormRoutePageV1,selectNormRoutesV1} from "../🏃️driver/🟦️.ts";
import {inferredV1,matchesSelectorV1,missingFeaturesV1,proveNormFeaturesV1,shownNumberV1,shownRatioV1,tracedV1,type NormFeatureRowV1,type NormTraceV1} from "../🏃️driver/🔁️features/🟦️.ts";

const rows=features.rows as unknown as readonly NormFeatureRowV1[],routes=table.routes.map(route=>route.id);
const artifacts=join(import.meta.dir,"..","..","..","🗿️artifacts");
const subset=(id:string)=>{
 const standards=join(artifacts,readdirSync(artifacts).find(name=>name.endsWith(id))!,"🏅️standards");
 const subsets=join(standards,readdirSync(standards)[0]!,"🪆️subsets");
 return join(subsets,readdirSync(subsets).find(name=>name.endsWith("any"))!);
};
const json=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const at=(value:unknown,path:string):unknown=>path.split(".").reduce((node:any,part)=>{
 const [,key,id]=part.match(/^([^[]+)(?:\[id=([^\]]+)\])?$/u)!;
 return id===undefined?node?.[key!]:node?.[key!]?.find((entry:any)=>entry.id===id);
},value as any);

test("the feature table satisfies its closed schema and names each route once",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Features"});
 expect(check(features),JSON.stringify(check.errors)).toBe(true);
 expect(rows.map(row=>row.id).sort()).toEqual([...routes].sort());
});

test("a route without a feature row or a checked inference is reported",()=>{
 expect(missingFeaturesV1(["en1990"],[])).toEqual(["en1990:open","en1990:edit","en1990:infer","en1990:export","en1990:undo"]);
 expect(missingFeaturesV1(["en1990"],[{...rows[0]!,id:"en1990",infer:null}])).toEqual(["en1990:infer"]);
});

test("every Norm route proves all five features",()=>{
 expect(missingFeaturesV1(routes,rows)).toEqual([]);
});

test("rows with a source repeat its fixture values and outcome row",()=>{
 for(const row of rows.filter(candidate=>candidate.source)){
  const root=subset(row.id),apply=join(root,"🧪️tests","🧫️fixtures","🧬️mutations",row.source!,"✅apply");
  expect(at(json(join(apply,"🔣️.before.json")),row.field.path),row.id).toEqual(row.field.old);
  expect(at(json(join(apply,"🔣️.after.json")),row.field.path),row.id).toEqual(row.field.new);
  if(row.infer?.utilisation===undefined)continue;
  const outcome=readdirSync(join(root,"🧪️tests")).map(name=>join(root,"🧪️tests",name,"🥒️.feature")).filter(existsSync).flatMap(path=>readFileSync(path,"utf8").split("\n"))
   .map(line=>line.split("|").map(cell=>cell.trim())).find(cells=>cells[2]?.includes(row.source+"/✅apply/🔣️.after.json")&&cells[3]===row.infer!.check);
  expect(outcome&&[outcome[4],Number(outcome[5])],row.id).toEqual([row.infer.status,row.infer.utilisation??0]);
 }
});

test("every inferred check is traced by a catalogue row or titled for the Checks window",()=>{
 for(const row of rows){
  if(!row.infer||row.infer.title)continue;
  const trace=json(join(subset(row.id),"🧭️spec-trace","🔣️.json")) as NormTraceV1;
  expect(tracedV1(trace,row.infer.check).some(item=>trace.sections.some(section=>section.specIds.includes(item.id))),row.id).toBe(true);
 }
});

test("displayed numbers are read in both notations",()=>{
 const cases:[("en"|"de"),string,number][]=[["en","100,000 kWh",100000],["de","100.000 kWh",100000],["en","0.012 m",0.012],["de","0,012 m",0.012],["de","1.5",1.5],["en","9 500 000 N·m",9500000],["de","≤ 2,4e+5",240000]];
 for(const [locale,text,value] of cases)expect(shownNumberV1(locale,text),text).toBe(value);
});

test("a named status follows the locale and the expected utilisation is a percentage",()=>{
 const infer={check:"c",status:"unverifiedBasis",utilisation:0.5} as const,reading={status:"Unverified basis",utilisation:50,computed:1};
 expect(inferredV1("en",infer,reading)).toBe(true);
 expect(inferredV1("en",infer,{...reading,utilisation:25})).toBe(false);
 expect(inferredV1("de",infer,reading)).toBe(false);
 expect(inferredV1("en",infer,{...reading,utilisation:null})).toBe(false);
});

test("a check that compared nothing shows a dash, which is not 0 %",()=>{
 const infer={check:"c",status:"unverifiedBasis",utilisation:null} as const,reading={status:"Unverified basis",utilisation:null,computed:0};
 expect(inferredV1("en",infer,reading)).toBe(true);
 expect(inferredV1("en",infer,{...reading,utilisation:0})).toBe(false);
 expect(inferredV1("en",{...infer,utilisation:0},reading)).toBe(false);
 const cases:[("en"|"de"),string,number|null][]=[["en","Utilization\n— ············",null],["en","Utilization\n0.0 % ░░░░░░░░░░┃░░",0],["de","Ausnutzung\n5,2 % █░░░░░░░░░┃░░",5.2],["de","Ausnutzung",NaN]];
 for(const [locale,text,value] of cases)expect(shownRatioV1(locale,text),text).toBe(value);
});

test("trace selectors match check ids by the shared vector of the Rust rule",()=>{
 for(const [selector,id,expected] of selectors as unknown as [string,string,boolean][])expect(matchesSelectorV1(selector,id),selector+" on "+id).toBe(expected);
});

const origin=normRouteBaseUrlV1(),served=origin===undefined?test.skip:test;
const selected=new Set(selectNormRoutesV1(table.routes).map(route=>route.id));

for(const row of rows.filter(candidate=>selected.has(candidate.id))){
 served(`the ${row.id} route edits, infers, exports and undoes one field in ${table.locales.join(" and ")}`,async()=>{
  const trace=json(join(subset(row.id),"🧭️spec-trace","🔣️.json")) as NormTraceV1;
  const browser=await normRouteChromiumV1().launch({args:[...policy.launchArgs]});
  try{
   for(const locale of table.locales){
    const pages:Awaited<ReturnType<typeof openNormRoutePageV1>>[]=[];
    const open=async()=>{const page=await openNormRoutePageV1(browser,{locale,viewport:{width:1440,height:1000}});pages.push(page);return page;};
    try{await proveNormFeaturesV1(open,origin!,locale as "en"|"de",row,trace);}finally{for(const page of pages)if(!page.isClosed())await page.close();}
   }
  }finally{await browser.close();}
 },2*(2*(policy.shellWaitMs+policy.pickerWaitMs)+60*policy.actionWaitMs));
}
