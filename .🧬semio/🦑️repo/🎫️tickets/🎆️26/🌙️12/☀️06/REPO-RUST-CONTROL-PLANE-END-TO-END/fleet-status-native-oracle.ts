import {execFileSync} from "node:child_process";
import {writeFileSync} from "node:fs";
import corpus from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import {filterFleetReportV1,fleetOriginsV1,formatFleetReportV1,formatFleetSummaryV1,renderFleetJsonV1,selectFleetSectionsV1,summarizeFleetReportV1,summarizeFleetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧬️schema/🔣️.json" with {type:"json"};

const root=process.cwd(),oracle=`${root}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧪️tests/🐍️.py`;
const seeded=execFileSync("python3",[oracle,"generate","11","8"],{encoding:"utf8",maxBuffer:1<<28}).trim().split("\n").map(line=>JSON.parse(line) as {id:string;language:"en"|"de";facts:any;report:any});
const cases=[...(corpus.cases as {id:string;language:"en"|"de";facts:any;report:any}[]).map(row=>({...row,embedded:false})),...seeded.map(row=>({...row,embedded:true}))];
const sections=schema.definitions.Policy.const.summary.sections;
const out=cases.map(row=>{
 const report=summarizeFleetV1(row.facts,row.language),summary=summarizeFleetReportV1(report,20),origins=fleetOriginsV1(report);
 const views:Record<string,unknown>={
  report:JSON.stringify(report,null,2),
  summaryJson:renderFleetJsonV1(summary),
  summaryText:formatFleetSummaryV1(row.language,summary),
  summaryLimited:summarizeFleetReportV1(report,2).runs,
  detailText:formatFleetReportV1(row.language,report,20),
  detailLimited:formatFleetReportV1(row.language,report,2),
  sections:Object.fromEntries(sections.map(name=>[name,formatFleetReportV1(row.language,report,20,new Set([name]))])),
  selection:JSON.stringify(selectFleetSectionsV1(report,["findings","sources","workers"])),
 };
 if(origins.length>0){const origin=origins[0]!,view=filterFleetReportV1(report,origin);views.origin={name:origin,text:formatFleetReportV1(row.language,view,20),json:JSON.stringify(selectFleetSectionsV1(view,sections,origin),null,2),known:origins};}
 try{filterFleetReportV1(report,"no-such-origin");}catch(error){views.unknownOrigin=(error as Error).message;}
 return {id:row.id,language:row.language,...row.embedded?{facts:row.facts}:{},views};
});
writeFileSync(`${root}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧪️tests/🧫️fixtures/🖨️views.json`,JSON.stringify({version:1,timeZone:"UTC",cases:out},null,1)+"\n");
console.log("cases",out.length);
