import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {limitsBaseOfJournalV1} from "../../⚖️judge/🟦️.ts";
import {limitsFormatV1,validateLimitsReportV1,type LimitsReportV1} from "../../🟦️.ts";
import {runLimitsCliV1} from "../../⌨️command/🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "./🧫️fixtures/📐️.json" with {type:"json"};

type Content=string|Readonly<{lines:number}>|null;
const text=(content:Exclude<Content,null>):string=>typeof content==="string"?content:Array.from({length:content.lines},(_,at)=>`export const x${at}=1;`).join("\n")+"\n";
const write=(folder:string,files:Readonly<Record<string,Content>>):void=>{
 for(const [file,content] of Object.entries(files)){
  const path=join(folder,file);
  if(content===null){rmSync(path,{force:true});continue;}
  mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text(content));
 }
};
const scratch=async(run:(folder:string)=>void|Promise<void>):Promise<void>=>{
 const folder=mkdtempSync(join(tmpdir(),"semio-judge-"));
 try{await run(folder);}finally{rmSync(folder,{recursive:true,force:true});}
};

test("the fixtures follow their schema",()=>{expect(validateJsonSchemaSubset(schema,corpus)).toEqual([]);});

for(const one of corpus.cases){
 test(one.name,()=>scratch(async folder=>{
  const root=join(folder,"root"),base=join(folder,"base"),before=one.before as Record<string,Content>,after=one.after as Record<string,Content>;
  write(root,before);write(base,before);write(root,after);
  const lines:string[]=[];
  expect(await runLimitsCliV1(root,["--gate",...Object.keys(after),`--base=${base}`,"--language=en","--json"],{},line=>lines.push(line),{directory:root,notice:()=>{}})).toBe(one.status);
  const report=JSON.parse(lines.at(-1)!) as LimitsReportV1;
  expect(validateLimitsReportV1(report)).toEqual([]);
  expect(report.rows.map(row=>({kind:row.kind,change:row.change,status:row.status,..."item" in row?{item:row.item}:{}}))).toEqual(one.expected as never);
  if(one.expected.some(row=>row.change==="inherited"))expect(limitsFormatV1(report,"de").join("\n")).toContain("ÜBERNOMMEN");
 }),60000);
}

test("an oversized crate takes a repair and refuses growth",()=>scratch(async folder=>{
 const root=join(folder,"root"),base=join(folder,"base"),comment=(bytes:number)=>"// "+"x".repeat(bytes)+"\n";
 const before={"a/Cargo.toml":'[package]\nname="semio-a"\nversion="0.1.0"\nedition="2021"\n',"a/src/lib.rs":comment(300000)};
 write(root,before);write(base,before);
 for(const [bytes,status,change] of [[290000,0,"inherited"],[300001,1,"worsened"]] as const){
  write(root,{"a/src/lib.rs":comment(bytes)});
  const lines:string[]=[];
  expect(await runLimitsCliV1(root,["--gate","a/src/lib.rs",`--base=${base}`,"--language=en","--json"],{},line=>lines.push(line),{directory:root,notice:()=>{}})).toBe(status);
  expect((JSON.parse(lines.at(-1)!) as LimitsReportV1).rows.filter(row=>row.kind==="source-bytes").map(row=>row.change)).toEqual([change]);
 }
}),60000);

test("the base comes from the replica journal",()=>scratch(async folder=>{
 const root=join(folder,"root"),store=join(folder,"store"),since=Date.now()-60000;
 const blob=(content:string):string=>{const sha=createHash("sha256").update(content).digest("hex");write(store,{[`v1/blobs/${sha.slice(0,2)}/${sha}`]:content});return sha;};
 const one=blob("one\n"),two=blob("two\n"),three=blob("three\n"),peer=blob("peer\n"),event=(path:string,at:number,sha256:string,base:string|null,origin="g1-own")=>JSON.stringify({version:1,hlc:`${at}-000000-${origin}`,operation:"put",path,sha256,base});
 write(store,{"v1/origins/g1-own/segments/000000000001.jsonl":[event("published.rs",since-5000,one,null),event("published.rs",since+10,two,one),event("published.rs",since+20,three,two),event("created.rs",since+10,one,null),event("edited.rs",since-5000,one,null)].join("\n")+"\n","v1/origins/g1-peer/segments/000000000001.jsonl":event("applied.rs",since+5,peer,null,"g1-peer")+"\n"});
 write(root,{"published.rs":"three\n","created.rs":"one\n","edited.rs":"unpublished\n","applied.rs":"peer\n","untouched.rs":"old\n","fresh.rs":"never published\n"});
 utimesSync(join(root,"untouched.rs"),new Date(since-100000),new Date(since-100000));
 const {base,unknown}=await limitsBaseOfJournalV1(root,{store,origin:"g1-own"},["published.rs","created.rs","edited.rs","applied.rs","untouched.rs","fresh.rs"],since);
 expect(Object.fromEntries([...base].map(([path,bytes])=>[path,bytes===null?null:Buffer.from(bytes).toString()]))).toEqual({"published.rs":"one\n","created.rs":null,"edited.rs":"one\n","fresh.rs":null});
 expect(unknown).toEqual([]);
}));
