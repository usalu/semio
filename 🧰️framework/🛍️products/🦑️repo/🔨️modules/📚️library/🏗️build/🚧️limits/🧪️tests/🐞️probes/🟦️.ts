import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,sep} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import texts from "../../📖️texts/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {limitsCheckV1,limitsFormatV1,validateLimitsReportV1,type LimitsFindingRowV1} from "../../🟦️.ts";
import {debugProbesOfV1} from "../../🐞️probes/🟦️.ts";

const root=import.meta.dir.split(sep).slice(0,import.meta.dir.split(sep).indexOf("🧰️framework")).join(sep),oracle=join(import.meta.dir,"🐍️oracle.py"),policyFile=join(import.meta.dir,"../../🔣️.json");
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-probes-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const python=(directory:string,cases:readonly {path:string;text:string;root?:string}[]):readonly (readonly (readonly [number,string,string])[])[]=>{
 write(directory,"oracle-cases.json",JSON.stringify(cases));
 const run=spawnSync("python3",["-I",oracle,join(directory,"oracle-cases.json"),policyFile],{encoding:"utf8",maxBuffer:1<<28});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};
const rows=(hits:ReturnType<typeof debugProbesOfV1>)=>hits.map(hit=>[hit.line,hit.rule,hit.item]);
const place=(directory:string)=>{for(const [file,text] of Object.entries(fixture.files))write(directory,file,text);};

test("the guard names every marker, macro and statement it refuses and both languages say the same with the allowed alternative",()=>{
 expect(policy.probes.markers).toEqual(["[DEBUG]","CLOSEDIAG","TEMPDIAG","VPHASE","TRACE-"]);
 expect([...policy.probes.macros,...policy.probes.alwaysMacros].sort()).toEqual(["dbg","eprint","eprintln","print","println"]);
 for(const key of ["debug.marker","debug.macro","debug.statement"] as const){
  const row=texts.messages[key],names=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort().join();
  expect(names(row.en)).toBe(names(row.de));
  for(const name of ["file","line","item","alternative"])expect(row.en).toContain("{"+name+"}");
 }
});

test("every fixture case yields exactly its expected probes (language-agnostic table)",scratch(directory=>{
 place(directory);
 for(const one of fixture.cases)expect(rows(debugProbesOfV1(one.path,one.text,{root:directory})),one.name).toEqual(one.expected);
}));

test("the independent Python scanner reproduces every fixture expectation and agrees with the TypeScript scan",scratch(directory=>{
 place(directory);
 const answers=python(directory,fixture.cases.map(one=>({path:one.path,text:one.text,root:directory})));
 fixture.cases.forEach((one,at)=>{
  expect(answers[at],one.name).toEqual(one.expected as never);
  expect(rows(debugProbesOfV1(one.path,one.text,{root:directory})),one.name).toEqual(answers[at]!);
 });
}));

test("the marker lines equal what grep -F finds (oracle: grep)",scratch(directory=>{
 const text=["a","let x=\"[DEBUG] one\";","b","// CLOSEDIAG","c TEMPDIAG d","VPHASE","fine","[TRACE-SEL]"].join("\n")+"\n";
 write(directory,"f.rs",text);
 const wanted=spawnSync("grep",["-n","-F","-e","[DEBUG]","-e","CLOSEDIAG","-e","TEMPDIAG","-e","VPHASE","-e","TRACE-","f.rs"],{cwd:directory,encoding:"utf8"}).stdout.split("\n").filter(Boolean).map(row=>Number(row.split(":")[0]));
 expect(debugProbesOfV1("lib/f.rs",text).filter(hit=>hit.rule==="marker").map(hit=>hit.line)).toEqual(wanted);
}));

test("the TypeScript scan equals the Python scan on real sources of the checkout",async()=>{
 const found:string[]=[],walk=(folder:string)=>{
  for(const name of readdirSync(join(root,folder)).sort()){
   if(found.length>=300||policy.probes.exemptSegments.includes(name))continue;
   const path=folder+"/"+name,info=statSync(join(root,path));
   if(info.isDirectory())walk(path);else if((name.endsWith(".rs")||name.endsWith(".ts"))&&info.size<400000)found.push(path);
  }
 };
 for(const folder of ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor","🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"])walk(folder);
 const cases=found.map(path=>({path,text:readFileSync(join(root,path),"utf8"),root}));
 const directory=mkdtempSync(join(tmpdir(),"semio-probes-"));
 try{
  const answers=python(directory,cases);
  cases.forEach((one,at)=>expect(rows(debugProbesOfV1(one.path,one.text,{root})),one.path).toEqual(answers[at]!));
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the limits check reports each probe as an over finding with file, line and the allowed alternative, in both languages, and not when debug is off",scratch(directory=>{
 place(directory);
 write(directory,"lib-crate/sub/🦀️.rs","pub fn f(){\n    eprintln!(\"[TRACE-SEL] x\");\n}\n");
 write(directory,"lib-crate/sub/🟦️.ts","debugger;\n");
 const report=limitsCheckV1(directory,["lib-crate"],{telemetry:join(directory,"none")}),found=report.rows.filter((row):row is LimitsFindingRowV1=>row.kind==="debug");
 expect(validateLimitsReportV1(report)).toEqual([]);
 expect(found.map(row=>[row.file,row.line,row.code,row.item]).sort()).toEqual([["lib-crate/sub/🟦️.ts",1,"statement","debugger"],["lib-crate/sub/🦀️.rs",2,"macro","eprintln"],["lib-crate/sub/🦀️.rs",2,"marker","TRACE-"]].sort());
 expect(found.length).toBe(3);
 const english=limitsFormatV1(report,"en").join("\n"),german=limitsFormatV1(report,"de").join("\n");
 expect(english).toContain("lib-crate/sub/🦀️.rs:2");expect(english).toContain("semio-framework-trace");expect(english).toContain("typed notice port");
 expect(german).toContain("lib-crate/sub/🦀️.rs:2");expect(german).toContain("Behebung");
 expect(limitsCheckV1(directory,["lib-crate"],{telemetry:join(directory,"none"),debug:false}).rows.filter(row=>row.kind==="debug")).toEqual([]);
}));
