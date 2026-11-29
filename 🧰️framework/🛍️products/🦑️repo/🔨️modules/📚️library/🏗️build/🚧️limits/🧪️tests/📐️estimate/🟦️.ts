import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import {limitsCheckV1,limitsFormatV1,limitsStatusV1,limitsTelemetryPeaksV1,validateLimitsReportV1} from "../../🟦️.ts";
import {estimateCapacityV1,estimateMegabytesV1,estimateUnitsV1} from "../../📐️estimate/🟦️.ts";
import {rustAggregatesV1,rustTokensV1} from "../../🧾️rust-source/🟦️.ts";

const NOW=1795827800000;
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-estimate-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const aggregate=(name:string,variants:number,attributes="snapshot = S, diff = D, schema = \"s\"")=>`#[derive(dsl::Mutations)]\n#[mutations(${attributes})]\npub enum ${name} {\n${Array.from({length:variants},(_,at)=>` V${at}(V${at}),`).join("\n")}\n}\n`;
const manifest=(name:string)=>`[package]\nname = "${name}"\nversion = "0.1.0"\n`;
const AT="agg/🦀️.rs",PACKAGE="agg/📦️packages/🦀️rust/Cargo.toml";
const rows=(directory:string,extra={})=>limitsCheckV1(directory,["agg"],{contract:null,telemetry:join(directory,"none"),...extra}).rows.filter(row=>row.kind==="estimate");

test("the predicted peak is the declared base plus the declared cost per thousand weighted variants, rounded up, equal to an independent recomputation, and the 695-variant unit lands at the measured 3.7 GB",()=>{
 const weights=[0,1,12,100,165,166,200,231,232,300,368,695],cases=weights.map(weighted=>({weighted,base:policy.estimate.baseMegabytes,perThousand:policy.estimate.megabytesPerThousandVariants,ceiling:policy.memory.ceilingMegabytes,warn:policy.warnBasisPoints.estimate}));
 const directory=mkdtempSync(join(tmpdir(),"semio-estimate-py-"));
 try{
  writeFileSync(join(directory,"c.json"),JSON.stringify(cases));
  const run=spawnSync("python3",["-I",join(import.meta.dir,"..","🐍️rust.py"),"estimate",join(directory,"c.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as {megabytes:number;status:string}[];
  weights.forEach((weighted,at)=>{expect(estimateMegabytesV1(weighted),String(weighted)).toBe(expected[at]!.megabytes);expect(limitsStatusV1(estimateMegabytesV1(weighted),policy.memory.ceilingMegabytes,policy.warnBasisPoints.estimate),String(weighted)).toBe(expected[at]!.status as "ok");});
 }finally{rmSync(directory,{recursive:true,force:true});}
 expect([estimateMegabytesV1(165),estimateMegabytesV1(166),estimateMegabytesV1(231),estimateMegabytesV1(232)]).toEqual([1226,1231,1536,1541]);
 expect(estimateCapacityV1(1536)).toBe(231);
 expect(Math.abs(estimateMegabytesV1(695)-3700)).toBeLessThan(50);expect(Math.abs(estimateMegabytesV1(12)-policy.estimate.calibration[1]!.megabytes)).toBeLessThan(100);
});

test("a unit holding aggregates is predicted from the variants of all of them, a grouped root counts its groups, and the row names unit, variants and the capacity",scratch(directory=>{
 write(directory,AT,aggregate("Big",250)+aggregate("Small",10));write(directory,PACKAGE,manifest("semio-s-big"));
 const units=estimateUnitsV1(directory,[{file:AT,aggregate:rustAggregatesV1(rustTokensV1(aggregate("Big",250)+aggregate("Small",10)),"Mutations","mutations")[0]!},{file:AT,aggregate:rustAggregatesV1(rustTokensV1(aggregate("Big",250)+aggregate("Small",10)),"Mutations","mutations")[1]!}]);
 expect(units.map(unit=>[unit.unit,unit.variants,unit.megabytes])).toEqual([["semio-s-big",260,estimateMegabytesV1(260)]]);
 const report=limitsCheckV1(directory,["agg"],{contract:null,telemetry:join(directory,"none")});
 expect(validateLimitsReportV1(report)).toEqual([]);
 const [row]=report.rows.filter(one=>one.kind==="estimate");
 expect(row).toMatchObject({kind:"estimate",subject:"semio-s-big",value:estimateMegabytesV1(260),limit:1536,status:"over",detail:{variants:260,aggregates:"Big, Small",capacity:231}});
 const english=limitsFormatV1(report,"en").join("\n"),german=limitsFormatV1(report,"de").join("\n");
 expect(english).toContain("unit semio-s-big: predicted peak 1672 MB of the 1536 MB ceiling (109 %) from 260 variants");expect(english).toContain("at most 231 variants");
 expect(german).toContain("Einheit semio-s-big: vorhergesagter Spitzenwert 1672 MB");expect(german).not.toContain("predicted peak");
 write(directory,AT,aggregate("Root",100,"grouped, snapshot = S, diff = D, schema = \"s\""));
 expect(rows(directory)).toEqual([]);
 write(directory,AT,aggregate("Edge",166));
 expect(rows(directory).map(one=>[one.kind==="estimate"?one.status:"",one.kind==="estimate"?one.value:0])).toEqual([["near",1231]]);
 write(directory,AT,aggregate("Edge",165));
 expect(rows(directory)).toEqual([]);
}));

test("a unit with a recorded peak gets its recorded row and no prediction, and a unit without a manifest is named by its folder",scratch(directory=>{
 write(directory,AT,aggregate("Big",250));write(directory,PACKAGE,manifest("semio-s-big"));
 expect(rows(directory).length).toBe(1);
 expect(rows(directory,{peaks:new Map([["semio_s_big",{megabytes:100,origin:"g1-m01",atMs:NOW}]])})).toEqual([]);
 rmSync(join(directory,PACKAGE));
 expect(rows(directory).map(one=>one.subject)).toEqual(["agg"]);
}));

test("build telemetry gives the highest peak and its wall time per unit, skips old rows, history without a unit suffix and torn lines",scratch(directory=>{
 const folder=join(directory,"t"),line=(unit:string,megabytes:number,atMs:number,wallMs:number)=>JSON.stringify({v:1,key:`pkg@${unit}|host|prototype|lib|h`,peakRssBytes:megabytes*1048576,wallMs,atMs});
 write(folder,"units-test-x64.jsonl",[line("semio_s_a",1200,NOW-5000,90000),line("semio_s_a",1800,NOW-4000,207000),line("semio_s_a",900,NOW-3000,1000),line("semio_s_old",2000,NOW-9*86400_000,1),"{torn",""].join("\n"));
 write(folder,"units.jsonl",line("semio_s_legacy",3000,NOW,1));
 const peaks=limitsTelemetryPeaksV1(folder,NOW);
 expect([...peaks.keys()]).toEqual(["semio_s_a"]);expect(peaks.get("semio_s_a")).toEqual({megabytes:1800,origin:"telemetry",atMs:NOW-4000,wallMs:207000});
 expect(limitsTelemetryPeaksV1(join(directory,"missing"),NOW).size).toBe(0);
}));
