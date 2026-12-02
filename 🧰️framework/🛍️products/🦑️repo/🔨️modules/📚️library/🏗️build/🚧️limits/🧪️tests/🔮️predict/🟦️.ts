import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {ADMISSION_POLICY_V1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {limitsClassOfV1,limitsFitV1,limitsPredictV1,limitsRecordsV1,limitsSplitV1,type LimitsPointV1} from "../../🔮️predict/🟦️.ts";
import {limitsFormatV1,limitsRunV1,validateLimitsReportV1,type LimitsMeasureRowV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-predict-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const oracle=(directory:string,cases:readonly unknown[]):any[]=>{
 write(directory,"cases.json",JSON.stringify(cases));
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(directory,"cases.json")],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 return JSON.parse(result.stdout);
};
const admission={headroom:ADMISSION_POLICY_V1.headroom,window:ADMISSION_POLICY_V1.window,quantile:ADMISSION_POLICY_V1.quantile};
const manifest=(name:string)=>`[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\n`;
const body=(lines:number)=>Array.from({length:lines},(_,at)=>`pub const x${at}:u8=1;`).join("\n")+"\n";
const unit=(crate:string,target:string,megabytes:number,lines:number,atMs:number)=>JSON.stringify({v:1,key:`${crate.replace(/_/gu,"-")}@${crate}|${target}|prototype|lib|abcdef`,peakRssBytes:megabytes*1048576,outputBytes:1,wallMs:1,cpuMs:1,remainingMs:1,atMs,lines});
const NOW=1795827800000;

test("the declared ceiling is 2 GB, the share 80 percent, and every class has a calibrated model with its evidence",()=>{
 expect([policy.predict.ceilingMegabytes,policy.warnBasisPoints.predict]).toEqual([2048,8000]);
 expect(policy.predict.calibration.map(row=>row.class).sort()).toEqual(Object.keys(policy.predict.classes).sort());
 for(const model of Object.values(policy.predict.classes))expect(model.baseMegabytes>0&&model.megabytesPerKloc>0&&model.marginMegabytes>0).toBe(true);
 expect(["host","wasm32-wasip2","wasm32-unknown-unknown","aarch64-apple-darwin"].map(limitsClassOfV1)).toEqual(["host","wasm32","wasm32","host"]);
});

test("the fit recovers a plane exactly and equals an independent least squares on seeded noisy data (oracle: Python fractions, numpy when installed)",scratch(directory=>{
 expect(limitsFitV1(fixture.plane.points)).toEqual(fixture.plane.model);
 expect(limitsFitV1(fixture.plane.points.slice(0,2))).toBeUndefined();
 let seed=12345;const next=()=>{seed=(seed*1103515245+12345)%2147483648;return seed/2147483648;};
 const points:LimitsPointV1[]=Array.from({length:80},()=>{const lines=50+Math.floor(next()*6000),dependencies=Math.floor(next()*40);return {kloc:lines/1000,dependencies,megabytes:Math.round(120+25*lines/1000+3*dependencies+(next()-.5)*160)};});
 const [expected]=oracle(directory,[{kind:"fit",points,quantile:policy.predict.marginQuantile}]),mine=limitsFitV1(points)!;
 expect(Math.abs(mine.baseMegabytes-expected.base)).toBeLessThanOrEqual(0.06);expect(Math.abs(mine.megabytesPerKloc-expected.kloc)).toBeLessThanOrEqual(0.06);expect(Math.abs(mine.megabytesPerDependency-expected.dependency)).toBeLessThanOrEqual(0.06);
 expect(mine.marginMegabytes).toBe(expected.margin);
 if(expected.numpy!==undefined)expect([mine.baseMegabytes,mine.megabytesPerKloc,mine.megabytesPerDependency].map((value,at)=>Math.abs(value-expected.numpy[at])<=0.06)).toEqual([true,true,true]);
}));

test("a prediction follows the model without a record and the unit's own peaks grown with its lines with one, as hand-computed and as the oracle computes it",scratch(directory=>{
 const cases=fixture.predictions.map(row=>({kind:"predict",...admission,window:"window" in row?row.window:admission.window,lines:row.lines,dependencies:row.dependencies,model:row.model,history:row.history})),expected=oracle(directory,cases);
 fixture.predictions.forEach((row,at)=>{
  const mine=limitsPredictV1({targetClass:row.targetClass as "host"|"wasm32",lines:row.lines,dependencies:row.dependencies,history:row.history},row.model,{...admission,window:"window" in row?row.window as number:admission.window});
  expect([mine.megabytes,mine.source,mine.targetClass] as unknown[],row.name).toEqual([row.megabytes,row.source,row.targetClass]);
  expect([mine.megabytes,mine.source] as unknown[],row.name).toEqual([expected[at].megabytes,expected[at].source]);
 });
}));

test("the split names the fewest equal parts that bring the peak below the target and the lines of one part (oracle: Python)",scratch(directory=>{
 const expected=oracle(directory,fixture.splits.map(row=>({kind:"split",...row})));
 fixture.splits.forEach((row,at)=>{const mine=limitsSplitV1(row.megabytes,row.lines,row.base,row.target);expect(mine).toEqual({parts:row.parts,partLines:row.partLines});expect(mine).toEqual(expected[at]);});
}));

test("recorded compiles are read per unit and class, newer than the declared age, with lines, skipping what does not parse",scratch(directory=>{
 write(directory,"units-a.jsonl",[unit("semio_s_a","host",800,1000,NOW-1000),unit("semio_s_a","wasm32-wasip2",1200,1000,NOW-500),unit("semio_s_old","host",5000,1000,NOW-9*86400_000),"not json",JSON.stringify({v:1,key:"x@y|host|prototype|lib|h",peakRssBytes:1,atMs:NOW,outputBytes:1,wallMs:1,cpuMs:1,remainingMs:1})].join("\n")+"\n");
 write(directory,"other.jsonl","ignored\n");
 const records=limitsRecordsV1(directory,NOW);
 expect([...records.keys()].sort()).toEqual(["semio_s_a|host","semio_s_a|wasm32"]);
 expect(records.get("semio_s_a|wasm32")).toEqual([{megabytes:1200,lines:1000,atMs:NOW-500}]);
 expect(limitsRecordsV1(join(directory,"missing"),NOW).size).toBe(0);
}));

test("a crate whose recorded peak grows with its lines past 80 percent of 2 GB warns with the split, and a small crate warns nothing",scratch(async directory=>{
 write(directory,"big/Cargo.toml",manifest("semio-s-big"));write(directory,"big/src/lib.rs",body(1099));
 write(directory,"small/Cargo.toml",manifest("semio-s-small"));write(directory,"small/src/lib.rs",body(99));
 write(directory,"telemetry/units-x.jsonl",[unit("semio_s_big","wasm32-wasip2",1500,1000,NOW-10),unit("semio_s_small","host",100,100,NOW-10)].join("\n")+"\n");
 const ports={peaks:new Map(),telemetry:join(directory,"telemetry"),nowMs:NOW},report=await limitsRunV1(directory,["big/src/lib.rs","small/src/lib.rs"],ports);
 const rows=(report.rows as readonly LimitsMeasureRowV1[]).filter(row=>row.kind==="predict");
 expect(validateLimitsReportV1(report)).toEqual([]);
 expect(rows.map(row=>[row.subject,row.status,row.value,row.limit])).toEqual([["semio-s-big","near",1878,2048]]);
 expect(rows[0]!.detail).toMatchObject({source:"history",class:"wasm32",lines:1100,parts:2,partLines:550,target:1536});
 const english=limitsFormatV1(report,"en").join("\n"),german=limitsFormatV1(report,"de").join("\n");
 expect(english).toContain("NEAR crate semio-s-big: predicted compile peak 1878 MB of the 2048 MB budget (92 %, history for wasm32, 1100 active lines");expect(english).toContain("split it into 2 crates of about 550 active lines");
 expect(german).toContain("vorhergesagter Übersetzungs-Spitzenwert 1878 MB");expect(german).toContain("in 2 Crates mit je etwa 550 aktiven Zeilen aufteilen");
 write(directory,"telemetry/units-x.jsonl",unit("semio_s_big","wasm32-wasip2",1900,1000,NOW-10)+"\n");
 const over=await limitsRunV1(directory,["big/src/lib.rs"],ports);
 expect((over.rows as readonly LimitsMeasureRowV1[]).filter(row=>row.kind==="predict").map(row=>[row.status,row.value])).toEqual([["over",2384]]);
 expect((over.rows as readonly LimitsMeasureRowV1[]).filter(row=>row.status==="over").map(row=>row.kind).sort()).toEqual(["memory","predict"]);
}));
