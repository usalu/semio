import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import {limitsCheckV1,limitsFilesV1,limitsFormatV1,limitsLinesV1,limitsPeaksV1,limitsStatusV1,validateLimitsReportV1,type LimitsMeasureRowV1,type LimitsReportV1,type LimitsStatusV1} from "../🟦️.ts";
import {runLimitsCliV1} from "../⌨️command/🟦️.ts";
import {landRunGatesV1,type LandGatePortsV1} from "../../🚉️land/🔬️gates/🟦️.ts";
import {readLandPolicyV1} from "../../🚉️land/🟦️.ts";
import {checkoutSnapshotMaterializationPrefixV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-limits-"));try{await storeGateV1.settle(directory);await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const body=(lines:number,end="\n")=>Array.from({length:lines},(_,at)=>"let x"+at+"=1;").join("\n")+(lines>0?end:"");
const alarm=(unit:string,megabytes:number,atMs:number)=>({version:1,atMs,reason:"ceiling",owner:`semio-build-scheduler rustc --crate-name ${unit} --edition=2021 `,megabytes,ceiling:{unit:unit+"|host",kind:"library",megabytes:1536,listed:false}});
const warden=(store:string,origin:string,alarms:unknown[])=>write(store,`v1/origins/${origin}/memory.json`,JSON.stringify({version:1,lastAlarms:alarms}));
const NOW=1795827800000;
const measured=(report:LimitsReportV1):readonly LimitsMeasureRowV1[]=>report.rows.filter((row):row is LimitsMeasureRowV1=>row.kind!=="lock"&&row.kind!=="derive"&&row.kind!=="debug");

test("both languages have every text and the declared limits are 4000 lines, 1536 MB and one 80 percent warning value per limit kind",()=>{
 for(const row of Object.values(texts.messages))expect(row.en.length>0&&row.de.length>0).toBe(true);
 for(const [key,row] of Object.entries(texts.messages)){const names=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort().join();expect(names(row.en),key).toBe(names(row.de));}
 expect([policy.lines.maximum,policy.memory.ceilingMegabytes]).toEqual([4000,1536]);expect(policy.warnBasisPoints).toEqual({lines:8000,memory:8000,estimate:8000,crate:8000,predict:8000});
});

test("the line count equals wc -l for terminated files and counts an unterminated last line (oracle: wc and Python)",scratch(directory=>{
 const cases=[{kind:"lines",text:""},{kind:"lines",text:"a"},{kind:"lines",text:"a\n"},{kind:"lines",text:"a\nb"},{kind:"lines",text:"\n\n"},{kind:"lines",text:body(3)},{kind:"lines",text:body(3,"")},{kind:"lines",text:"ü\r\nß\n"}];
 write(directory,"cases.json",JSON.stringify(cases));
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(directory,"cases.json")],{encoding:"utf8"});
 expect(python.status).toBe(0);
 const expected=JSON.parse(python.stdout) as number[];
 cases.forEach((one,at)=>{
  expect(limitsLinesV1(one.text),JSON.stringify(one.text)).toBe(expected[at]!);
  if(one.text.endsWith("\n")){write(directory,"f.txt",one.text);const wc=spawnSync("wc",["-l",join(directory,"f.txt")],{encoding:"utf8"});expect(Number(wc.stdout.trim().split(/\s+/u)[0])).toBe(limitsLinesV1(one.text));}
 });
}));

test("the status thresholds are exact in integer arithmetic around 80 percent and the limit (oracle: Python)",scratch(directory=>{
 const values=[0,1,3199,3200,3201,3999,4000,4001,9000],cases=values.map(value=>({kind:"status",value,limit:4000,warn:8000})).concat([1228,1229,1536,1537].map(value=>({kind:"status",value,limit:1536,warn:8000})));
 write(directory,"cases.json",JSON.stringify(cases));
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(directory,"cases.json")],{encoding:"utf8"}),expected=JSON.parse(python.stdout) as {status:string;bp:number}[];
 cases.forEach((one,at)=>expect(limitsStatusV1(one.value,one.limit,one.warn),`${one.value}/${one.limit}`).toBe(expected[at]!.status as LimitsStatusV1));
 expect(limitsStatusV1(3199,4000,policy.warnBasisPoints.lines)).toBe("ok");expect(limitsStatusV1(3200,4000,policy.warnBasisPoints.lines)).toBe("near");expect(limitsStatusV1(1228,1536,policy.warnBasisPoints.memory)).toBe("ok");expect(limitsStatusV1(1229,1536,policy.warnBasisPoints.memory)).toBe("near");expect(limitsStatusV1(4000,4000,8000)).toBe("near");expect(limitsStatusV1(4001,4000,8000)).toBe("over");
}));

test("files below a folder are walked in order, generated folders, declaration files and other extensions are skipped",scratch(directory=>{
 for(const file of ["a/z.ts","a/b/y.rs","a/target/x.rs","a/node_modules/n.ts","a/🗑️generated/g.ts","a/d.d.ts","a/readme.md","a/c.py"])write(directory,file,"x\n");
 expect(limitsFilesV1(directory,["a"]).files).toEqual(["a/b/y.rs","a/c.py","a/z.ts"]);
 expect(limitsFilesV1(directory,["a/z.ts","a/readme.md","missing.ts"]).files).toEqual(["a/z.ts"]);
}));

test("a file at 80 percent of the line limit warns near, above the limit over, below nothing",scratch(directory=>{
 write(directory,"src/ok.ts",body(3199));write(directory,"src/near.ts",body(3200));write(directory,"src/full.ts",body(4000));write(directory,"src/over.ts",body(4001,""));
 const report=limitsCheckV1(directory,["src"]);
 expect(validateLimitsReportV1(report)).toEqual([]);
 expect(measured(report).map(row=>[row.subject,row.status,row.value])).toEqual([["src/over.ts","over",4001],["src/full.ts","near",4000],["src/near.ts","near",3200]]);
 expect(report.counts).toEqual({near:2,over:1});expect(report.files).toBe(4);
}));

test("memory peaks come from the wardens of all machines, the highest per unit, not older than seven days",scratch(directory=>{
 warden(directory,"g1-m01",[alarm("semio_s_big",1400,NOW-1000),alarm("semio_s_old",2000,NOW-8*86400_000)]);
 warden(directory,"g1-m02",[alarm("semio_s_big",1597,NOW-5000),alarm("semio_s_small",100,NOW)]);
 write(directory,"v1/origins/g1-m03/memory.json","not json");
 const peaks=limitsPeaksV1(directory,NOW);
 expect(peaks.get("semio_s_big")).toEqual({megabytes:1597,origin:"g1-m02",atMs:NOW-5000});
 expect(peaks.has("semio_s_old")).toBe(false);expect(peaks.get("semio_s_small")!.megabytes).toBe(100);
}));

test("a changed Rust file warns for its compile unit at 80 percent of the memory ceiling and never guesses an unknown unit",scratch(directory=>{
 write(directory,"✏️s/big/Cargo.toml",'[package]\nname="semio-s-big"\nversion="0.1.0"\n');write(directory,"✏️s/big/src/lib.rs","pub fn a(){}\n");
 write(directory,"✏️s/mid/Cargo.toml",'[package]\nname="semio_s_mid"\nversion="0.1.0"\n');write(directory,"✏️s/mid/src/lib.rs","pub fn a(){}\n");
 write(directory,"✏️s/new/Cargo.toml",'[package]\nname="semio_s_new"\nversion="0.1.0"\n');write(directory,"✏️s/new/src/lib.rs","pub fn a(){}\n");
 warden(directory,"g1-m10",[alarm("semio_s_big",1750,NOW),alarm("semio_s_mid",1228,NOW)]);
 const report=limitsCheckV1(directory,["✏️s/big/src/lib.rs","✏️s/mid/src/lib.rs","✏️s/new/src/lib.rs"],{store:directory,nowMs:NOW});
 expect(measured(report).map(row=>[row.kind,row.subject,row.status,row.value,row.origin])).toEqual([["memory","semio-s-big","over",1750,"g1-m10"]]);
 const near=limitsCheckV1(directory,["✏️s/mid"],{store:directory,nowMs:NOW});
 expect(measured(near)).toEqual([]);expect(near.crates).toBe(1);expect(near.peaks).toBe(2);
 warden(directory,"g1-m11",[alarm("semio_s_mid",1229,NOW)]);
 expect(measured(limitsCheckV1(directory,["✏️s/mid"],{store:directory,nowMs:NOW})).map(row=>[row.subject,row.status])).toEqual([["semio_s_mid","near"]]);
}));

test("a changed Rust file in the layout of this repository finds its crate for the recorded peak, from the file upward, without indexing the checkout",scratch(directory=>{
 write(directory,"x/📦️packages/🦀️rust/Cargo.toml",'[package]\nname="semio-s-laid"\nversion="0.1.0"\n\n[lib]\npath="../../🦀️.rs"\n');write(directory,"x/🦀️.rs","pub fn a(){}\n");write(directory,"x/m/🦀️.rs","pub fn b(){}\n");
 warden(directory,"g1-m10",[alarm("semio_s_laid",1750,NOW)]);
 for(const path of ["x/🦀️.rs","x/m/🦀️.rs","x"])expect(measured(limitsCheckV1(directory,[path],{store:directory,nowMs:NOW})).map(row=>[row.kind,row.subject,row.status,row.value]),path).toEqual([["memory","semio-s-laid","over",1750]]);
}));

test("the report prints in the chosen language only, with the head, one line per finding and the clean line",scratch(directory=>{
 write(directory,"src/over.ts",body(4100));
 const report=limitsCheckV1(directory,["src"]),english=limitsFormatV1(report,"en"),german=limitsFormatV1(report,"de");
 expect(english[0]).toContain("1 over");expect(english[1]).toContain("src/over.ts: 4100 of 4000 lines (103 %)");expect(german[1]).toContain("4100 von 4000 Zeilen");expect(german[1]).not.toContain("lines");
 write(directory,"clean/a.ts","x\n");
 expect(limitsFormatV1(limitsCheckV1(directory,["clean"]),"en")[0]).toContain("nothing near or over (source lines from 80 % of 4000");
}));

test("the command exits 0 for near, 1 for over or near with --strict, 2 for usage, and prints JSON that matches the schema",scratch(async directory=>{
 write(directory,"src/near.ts",body(3500));write(directory,"src/over.ts",body(4500));
 const out:string[]=[],run=(args:string[])=>{out.length=0;return runLimitsCliV1(directory,args,{SEMIO_LANGUAGE:"en"},line=>out.push(line),{directory,check:{peaks:new Map()}});};
 expect(await run(["src/near.ts"])).toBe(0);expect(out.join("\n")).toContain("NEAR src/near.ts");
 expect(await run(["src/near.ts","--strict"])).toBe(1);
 expect(await run(["src"])).toBe(1);
 expect(await run(["src","--json"])).toBe(1);expect(validateLimitsReportV1(JSON.parse(out.at(-1)!))).toEqual([]);
 expect(await run([])).toBe(2);expect(await run(["--all","src"])).toBe(2);expect(await run(["--bogus","src"])).toBe(2);
 expect(await run(["nope.ts"])).toBe(2);
 expect(await runLimitsCliV1(directory,["src/near.ts","--language","de"],{},line=>out.push(line),{directory,check:{peaks:new Map()}})).toBe(0);expect(out.at(-1)).toContain("NAHE");
}));

test("the limits gate warns for a written crate near the active line boundary of the compiler admission and for its predicted peak, still never failing the landing",scratch(async directory=>{
 const overlay=join(directory,"overlay"),live=join(directory,"live");
 write(overlay,"c/Cargo.toml",'[package]\nname="gated"\nversion="0.1.0"\n\n[package.metadata.semio.rust-source-boundary]\nmaxSourceBytes=262144\nmaxSourceFiles=32\nmaxActiveLines=100\n');write(overlay,"c/src/lib.rs",body(90));write(live,"x","");
 const notices:string[]=[],stub:LandGatePortsV1={notice:line=>notices.push(line),typecheck:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),bench:async()=>({passed:true,lines:[]}),environment:{}};
 const changeset={stage:{version:1 as const,id:"t",lane:"T",title:"t",bases:{"c/src/lib.rs":null},deletes:[]},entries:[{path:"c/src/lib.rs",op:"write" as const,base:null,after:"0",area:"c"}],bytes:new Map<string,Uint8Array>([["c/src/lib.rs",new Uint8Array()]])};
 const rows=await landRunGatesV1({root:live,overlay,cacheDirectory:join(directory,"cache"),changeset,language:"en",bench:false},stub,readLandPolicyV1());
 const gate=rows.find(row=>row.id==="limits")!;
 expect(gate.status).toBe("passed");expect(gate.detail.join("\n")).toContain("NEAR crate gated: 91 of 100 active lines");expect(notices.join("\n")).toContain("NEAR crate gated");
}));

test("the limits gate of repo land check warns for every written source and never fails the landing for lines",scratch(async directory=>{
 const overlay=join(directory,"overlay"),live=join(directory,"live");
 write(overlay,"lib/big.rs",body(3600));write(live,"x","");
 const notices:string[]=[],stub:LandGatePortsV1={notice:line=>notices.push(line),typecheck:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),bench:async()=>({passed:true,lines:[]}),environment:{}};
 const changeset={stage:{version:1 as const,id:"t",lane:"T",title:"t",bases:{"lib/big.rs":null},deletes:[]},entries:[{path:"lib/big.rs",op:"write" as const,base:null,after:"0",area:"lib"}],bytes:new Map<string,Uint8Array>([["lib/big.rs",new Uint8Array()]])};
 const rows=await landRunGatesV1({root:live,overlay,cacheDirectory:join(directory,"cache"),changeset,language:"en",bench:false},stub,readLandPolicyV1());
 const gate=rows.find(row=>row.id==="limits")!;
 expect(gate.status).toBe("passed");expect(gate.detail.join("\n")).toContain("lib/big.rs: 3600 of 4000 lines");expect(notices.join("\n")).toContain("NEAR lib/big.rs");
 const none=await landRunGatesV1({root:live,overlay,cacheDirectory:join(directory,"cache"),changeset:{...changeset,entries:[{path:"lib/x.md",op:"write" as const,base:null,after:"0",area:"lib"}]},language:"en",bench:false},stub,readLandPolicyV1());
 expect(none.find(row=>row.id==="limits")!.status).toBe("passed");
}));

test("the limits gate of repo land check fails a written path that no build can materialize and passes one within the bound",scratch(async directory=>{
 const overlay=join(directory,"overlay"),live=join(directory,"live"),environment={SEMIO_LAND_CACHE:join(directory,"cache")},prefix=checkoutSnapshotMaterializationPrefixV1(live,environment),over="✏️s/"+"f".repeat(256-prefix.length-4+1),ok="✏️s/"+"f".repeat(256-30-live.length-1-4);
 write(overlay,over,"{}");write(overlay,ok,"{}");write(live,"x","");
 const stub:LandGatePortsV1={notice:()=>{},typecheck:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),bench:async()=>({passed:true,lines:[]}),environment};
 const run=(path:string)=>landRunGatesV1({root:live,overlay,cacheDirectory:join(directory,"cache"),changeset:{stage:{version:1 as const,id:"t",lane:"T",title:"t",bases:{[path]:null},deletes:[]},entries:[{path,op:"write" as const,base:null,after:"0",area:"lib"}],bytes:new Map<string,Uint8Array>([[path,new Uint8Array()]])},language:"en",bench:false},stub,readLandPolicyV1());
 const failed=(await run(over)).find(row=>row.id==="limits")!,passed=(await run(ok)).find(row=>row.id==="limits")!;
 expect(failed.status).not.toBe("passed");expect(failed.detail.join("\n")).toContain("257 of 256 characters");
 expect(passed.status).toBe("passed");
}));
