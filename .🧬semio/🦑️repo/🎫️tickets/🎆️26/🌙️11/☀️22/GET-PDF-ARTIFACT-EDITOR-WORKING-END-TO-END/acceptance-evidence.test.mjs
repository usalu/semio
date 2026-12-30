import {test,after} from "node:test";
import assert from "node:assert/strict";
import {mkdtemp,mkdir,writeFile,rm,symlink} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {join} from "node:path";
import {readJobEvidence,validateJobEvidence} from "./acceptance-evidence.mjs";
import {passed} from "./reconcile-pages-acceptance.mjs";
import {readFileSync} from "node:fs";
const cases=JSON.parse(readFileSync(new URL("./acceptance-evidence-cases.json",import.meta.url),"utf8"));
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const root=await mkdtemp(join(generated,"evidence-test-"));
after(()=>rm(root,{recursive:true,force:true}));
test("neutral evidence cases",()=>{
  for(const row of cases) assert.equal(validateJobEvidence(row.job,row.value).pass,row.pass,row.name);
});
test("missing, malformed and misdirected evidence cannot pass",async()=>{
  const job={name:"generic",script:"sweep-wave3.ts",args:[],env:{}};
  const genericValue=[{step:"restore",pass:true}];
  assert.equal((await readJobEvidence(root,job)).reason,"missing-evidence");
  await mkdir(join(root,job.name));
  const path=join(root,job.name,"journey.json");
  await writeFile(path,"{");
  assert.equal((await readJobEvidence(root,job)).reason,"invalid-json");
  await writeFile(path,JSON.stringify(genericValue));
  const first=await readJobEvidence(root,job);
  assert.equal(first.pass,true);
  await writeFile(path,JSON.stringify(genericValue)+"\n");
  const second=await readJobEvidence(root,job);
  assert.equal(second.pass,true);
  assert.match(second.sha256,/^[a-f0-9]{64}$/u);
  assert.notEqual(second.sha256,first.sha256);
  await rm(path);
  await mkdir(path);
  assert.equal((await readJobEvidence(root,job)).reason,"invalid-evidence-path");
  await rm(path,{recursive:true});
  try {
    await symlink(join(root,"missing.json"),path);
    assert.equal((await readJobEvidence(root,job)).reason,"invalid-evidence-path");
  } catch (error) {
    if (!["EPERM","EACCES","ENOTSUP"].includes(error.code)) throw error;
  }
  assert.equal((await readJobEvidence(root,{...job,name:"../escape"})).reason,"invalid-job-name");
});
test("exact site, order, count and successful exits remain required",()=>{
  const identity={sha256:"1".repeat(64),captureSha256:"2".repeat(64)};
  const evidence=["a","b"].map((name,index)=>({name,pass:true,sha256:String(index+3).repeat(64)}));
  const results=evidence.map(({name,sha256})=>({name,exitCode:0,evidenceSha256:sha256}));
  const good={site:"/site",siteIdentity:identity,interrupted:false,results};
  assert.equal(passed("/site",["a","b"],good,identity,evidence),true);
  assert.equal(passed("/other",["a","b"],good,identity,evidence),false);
  assert.equal(passed("/site",["b","a"],good,identity,evidence),false);
  assert.equal(passed("/site",["a"],good,identity,evidence),false);
  assert.equal(passed("/site",["a","b"],{...good,interrupted:true},identity,evidence),false);
  assert.equal(passed("/site",["a","b"],{...good,results:[results[0],{...results[1],exitCode:1}]},identity,evidence),false);
});


test("extraction evidence binds exact locale, download and PDF oracle",()=>{
  for(const locale of ["en","de"]) {
    const job={name:"extraction-"+locale,script:"sweep-image-extraction.ts",args:[locale],env:{}};
    const detail={locale,fixtureVerified:true,opened:true,buttonVisible:true,downloaded:true,name:locale==="en"?"images.zip":"bilder.zip",oraclePass:true,oracleOutput:"zip: both independently extracted PDF images preserved and decoded",phase:"complete",error:""};
    const rows=[{step:locale+": mounted image extraction preserves both source images",pass:true,evidence:detail},{step:locale+" image extraction: no console errors beyond known noise",pass:true,evidence:{faults:[],intended:[]}}];
    assert.equal(validateJobEvidence(job,rows).pass,true);
    for(const bad of [{...detail,locale:locale==="en"?"de":"en"},{...detail,name:"wrong.zip"},{...detail,oraclePass:false},{...detail,oracleOutput:""},{...detail,phase:"download"}]) assert.equal(validateJobEvidence(job,[{...rows[0],evidence:bad},rows[1]]).pass,false);
    assert.equal(validateJobEvidence(job,[rows[0]]).pass,false);
    assert.equal(validateJobEvidence(job,[rows[0],{...rows[1],evidence:{faults:["error"]}}]).pass,false);
    assert.equal(validateJobEvidence({...job,name:"extraction-wrong"},rows).pass,false);
  }
});


test("optional attachment and page organization evidence is complete and locale bound",()=>{
  for(const locale of ["en","de"]) for(const attachment of [true,false]) {
    const gate=attachment?"attachments":"page-organization";
    const job={name:gate+"-"+locale,script:attachment?"sweep-attachments-draft.ts":"sweep-page-organization-draft.ts",args:[locale],env:{}};
    const proof={bytes:1,sha256:"a".repeat(64)};const artifacts=Object.fromEntries(["source","original","added","initialDownload","addedSave","removedSave","reloadSave","reopenedDownload"].map(name=>[name,proof]));
    const base=attachment?{source:true,inspected:true,download:true,added:true,removed:true,reloaded:true,priorChanged:true,reopened:true,reopenedDownload:true,reopenNotice:"shell.documentTransfer.file-opened|fixture",artifacts,details:["both PDF readers agree on source","download bytes match original.bin","both PDF readers agree on added","both PDF readers agree on removed","both PDF readers agree on removed","download bytes match added.bin"]}:{source:true,extracted:true,moved:true,removed:true,restored:true,reopened:true,details:["both PDF readers agree on source","both PDF readers agree on extracted","both PDF readers agree on moved","both PDF readers agree on removed","both PDF readers agree on removed","both PDF readers agree on removed"]};
    const detail={...base,phase:"complete",error:""};
    const rows=[{step:locale+(attachment?": attachment panel inspect download add remove and restore":": public page organization survives Save and reopen"),pass:true,evidence:detail},{step:locale+(attachment?" attachment panel: no console errors beyond known noise":" page organization: no console errors beyond known noise"),pass:true,evidence:{faults:[],intended:[]}}];
    assert.equal(validateJobEvidence(job,rows).pass,true);
    for(const bad of [{...detail,source:false},{...detail,phase:"remove"},{...detail,details:detail.details.slice(0,-1)},{...detail,details:detail.details.map((x,i)=>i===1?"wrong oracle":x)}]) assert.equal(validateJobEvidence(job,[{...rows[0],evidence:bad},rows[1]]).pass,false);
    assert.equal(validateJobEvidence(job,[rows[0]]).pass,false);
    assert.equal(validateJobEvidence(job,[rows[0],{...rows[1],evidence:{faults:["error"]}}]).pass,false);
    assert.equal(validateJobEvidence({...job,name:gate+"-other"},rows).pass,false);
    assert.equal(validateJobEvidence({...job,args:[locale==="en"?"de":"en"]},rows).pass,false);
  }
});

test("merge evidence was unsupported before the gate and now accepts both locales",async()=>{
  const current=readFileSync(new URL("./acceptance-evidence.mjs",import.meta.url),"utf8");
  const start=current.indexOf('  if (job.script === "sweep-merge-pages-draft.ts") {');
  const end=current.indexOf('  if (job.script === "sweep-image-extraction.ts") {',start);
  assert.ok(start>=0&&end>start);
  const previous=(current.slice(0,start)+current.slice(end)).replace(' "sweep-merge-pages-draft.ts",','')
    .replace(/from "(\.\/[^"]+)"/gu, (_, relative) => 'from "' + new URL(relative, import.meta.url).href + '"');
  const old=await import("data:text/javascript;base64,"+Buffer.from(previous).toString("base64"));
  for(const locale of ["en","de"]){
    const row=cases.find(item=>item.name==="merge "+locale+" accepted");
    assert.equal(old.validateJobEvidence(row.job,row.value).pass,false);
    assert.equal(validateJobEvidence(row.job,row.value).pass,true);
  }
});
