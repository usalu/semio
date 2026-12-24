import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {createRequire} from "node:module";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {stageQuickCheckV1,stageTypeFindingsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const write=(root:string,files:Readonly<Record<string,string>>):void=>{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}};
/** 🔮️ The independent answer: the compiler's own command line on a copy that holds live plus stage, limited to the staged files, without what the live copy already reports. */
function compiler(root:string,files:readonly string[]):string[]{
 const command=createRequire(import.meta.url).resolve("typescript/bin/tsc"),run=spawnSync(process.execPath,[command,"-p",root,"--pretty","false"],{encoding:"utf8",cwd:root});
 return [...run.stdout.matchAll(/^(.+?)\(\d+,\d+\): error TS(\d+):/gmu)].filter(match=>files.includes(match[1]!)).map(match=>match[1]+" "+match[2]);
}

for(const row of fixture.cases)test(row.name,()=>{
 const sandbox=realpathSync(mkdtempSync(join(tmpdir(),"quickcheck-"))),live=join(sandbox,"live"),merged=join(sandbox,"merged");
 try{
  const config=JSON.stringify(fixture.tsconfig),liveFiles=row.live as unknown as Record<string,string>,stageFiles=row.stage as unknown as Record<string,string>;
  write(live,{...liveFiles,"tsconfig.json":config});write(merged,{...liveFiles,...stageFiles,"tsconfig.json":config});
  for(const path of row.deletes as string[])rmSync(join(merged,path));
  const found=stageTypeFindingsV1(live,new Map(Object.entries(stageFiles).map(([path,text])=>[path,new TextEncoder().encode(text)])),row.deletes as string[]).findings.map(finding=>finding.path+" "+finding.code);
  const staged=Object.keys(stageFiles),before=compiler(live,staged);
  expect(found.sort()).toEqual((row.errors as [string,number][]).map(([path,code])=>path+" "+code).sort());
  expect(found).toEqual(compiler(merged,staged).filter(error=>!before.includes(error)).sort());
 }finally{rmSync(sandbox,{recursive:true,force:true});}
},60000);

for(const [name,path,text,status] of [["a type correct stage","a.ts","export const a=1;\n","passed"],["a stage with a type error","a.ts","export const a:number=\"one\";\n","failed"],["a stage without TypeScript","a.rs","fn main(){}\n","passed"]] as const)test(`the command states its verdict for ${name} in both languages`,async()=>{
 const sandbox=realpathSync(mkdtempSync(join(tmpdir(),"quickcheck-"))),live=join(sandbox,"live"),stage=join(sandbox,"stage");
 try{
  write(live,{"tsconfig.json":JSON.stringify(fixture.tsconfig)});
  write(stage,{["tree/"+path]:text,"stage.json":JSON.stringify({version:1,id:"quick",lane:"agent",title:"quick",bases:{[path]:null},deletes:[]})});
  for(const language of ["en","de"] as const){
   const result=await stageQuickCheckV1({root:live,directory:stage,files:[],language,environment:{}});
   expect(result).toMatchObject({command:"quickcheck",status,overlay:""});
   expect(result.lines.at(-1)).toStartWith(language==="en"?"Own files only":"Nur eigene Dateien");
  }
 }finally{rmSync(sandbox,{recursive:true,force:true});}
},60000);
