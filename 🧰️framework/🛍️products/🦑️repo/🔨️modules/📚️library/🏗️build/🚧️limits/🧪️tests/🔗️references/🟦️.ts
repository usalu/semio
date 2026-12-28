import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {referenceCheckV1} from "../../🔗️references/🟦️.ts";
import {limitsFormatV1,validateLimitsReportV1,type LimitsFindingRowV1,type LimitsReportV1} from "../../🟦️.ts";
import {runLimitsCliV1} from "../../⌨️command/🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "./🧫️fixtures/📐️.json" with {type:"json"};

type Case=(typeof corpus.cases)[number];
const single={...policy,references:{...policy.references,workspaces:["Cargo.toml"]}};
const scratch=async(files:Case["files"],run:(root:string)=>void|Promise<void>):Promise<void>=>{
 const root=mkdtempSync(join(tmpdir(),"semio-references-"));
 try{for(const [file,text] of Object.entries(files as Record<string,string>)){mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);}await run(root);}
 finally{rmSync(root,{recursive:true,force:true});}
};
const rustc=spawnSync("rustc",["--version"]).status===0;

test("the fixtures follow their schema",()=>{expect(validateJsonSchemaSubset(schema,corpus)).toEqual([]);});

for(const one of corpus.cases){
 test(one.name,()=>scratch(one.files,root=>{
  expect(referenceCheckV1(root,one.changed,{},single).findings.map(({code,file,item,line})=>({code,file,item,line}))).toEqual(one.findings as never);
 }));
 const oracle="oracle" in one?one.oracle:undefined;
 if(oracle!==undefined)test.skipIf(!rustc)(`${one.name} (oracle: rustc)`,()=>scratch(one.files,root=>{
  const result=spawnSync("rustc",["--edition=2021","--crate-type=lib","--emit=metadata","--error-format=short","-o",join(root,"case.rmeta"),join(root,oracle.entry)],{encoding:"utf8"});
  expect([...new Set([...result.stderr.matchAll(/error\[(E\d{4})\]/gu)].map(match=>match[1]!))].sort()).toEqual([...oracle.errors].sort());
 }));
}

test("repo limits --gate takes deleted files, refuses with status 1 and names each reason in both languages",()=>{
 const one=corpus.cases[0]!;
 return scratch(one.files,async root=>{
  for(const language of ["en","de"] as const){
   const lines:string[]=[];
   expect(await runLimitsCliV1(root,["--gate",...one.changed,"a/src/gone.rs",`--language=${language}`,"--json"],{},line=>lines.push(line),{directory:root,notice:()=>{}})).toBe(1);
   const report=JSON.parse(lines.at(-1)!) as LimitsReportV1;
   expect(validateLimitsReportV1(report)).toEqual([]);
   const rows=report.rows.filter(row=>row.kind==="reference") as LimitsFindingRowV1[];
   expect(rows.map(({code,file,item,line,status})=>({code,file,item,line,status}))).toEqual([{...one.findings[0]!,status:"over"}] as never);
   expect(limitsFormatV1(report,language).join("\n")).toContain(`${one.findings[0]!.file}:${one.findings[0]!.line}: semio_b`);
  }
  expect(await runLimitsCliV1(root,["a/src/gone.rs","--language=en"],{},()=>{},{directory:root,notice:()=>{}})).toBe(2);
 });
},60000);
