/** 🚦 Publishes a qualified IFC source cut and exact standalone package. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,mkdtemp,readFile,realpath,rename,rm} from "node:fs/promises";
import {join,relative,resolve,sep} from "node:path";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {readLog,readRun,invoke} from "./ifc-r372-recovery-sidecar.ts";
import {claimIfcReleaseOwner} from "./ifc-prepared-release-owner.ts";
import {inspectIfcSourceJournal,prepareIfcSourceJournal} from "./ifc-source-stage-journal.ts";
import {preparePagesJournal} from "./ifc-pages-stage-journal.ts";
import {publishIfcPreparedRelease} from "./ifc-prepared-release.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

type ReleaseConfig={
 release:string;
 candidate:string;
 pin:string;
 prior:string;
 sourcePin:string;
 geometry:string;
 sourceFiles:number;
 cases:readonly number[];
 slices:ReadonlyArray<{engine:string;files:readonly string[]}>;
 previousRun:string;
 physicalTests:readonly string[];
 journalRevision?:number;
 readUpdates:()=>Promise<ReadonlyMap<string,string>>;
 readPrevious?:(path:string)=>Promise<Uint8Array|undefined>;
 fingerprint:(updates?:ReadonlyMap<string,string>)=>Promise<string>;
};

/** 🔏 Publishes only after exact test evidence and the ordinary installed build agree. */
export async function publishFocusedIfcRelease(config:ReleaseConfig){
 const {release,candidate,pin,prior,sourcePin,geometry,sourceFiles,cases,slices,previousRun,physicalTests,readUpdates,fingerprint,journalRevision=1}=config;
 assert.match(release,/^r[0-9]+$/u);
 const work=resolve("."),root=import.meta.dirname,generated=resolve(root,"🗑️generated"),checkout=resolve("../ifc.semio-tech.com");
 assert.ok(Number.isSafeInteger(journalRevision)&&journalRevision>=1);
 const journal=join(generated,release+"-publish"+(journalRevision===1?"":"-"+journalRevision)),source=join(journal,"source"),pages=join(journal,"pages");
 const command="ifc-"+release+"-release --publish";
 const [mode,qualification,registry]=Bun.argv.slice(2);
 assert.ok(mode==="--preflight"||mode==="--publish");
 assert.ok(qualification&&registry&&/^[0-9a-f]{64}$/u.test(registry));
 const hash=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
 const present=(path:string)=>lstat(path).catch(error=>{if(error.code!=="ENOENT")throw error;});
 const regular=async(path:string)=>{
  assert.ok((await lstat(path)).isFile()&&await realpath(path)===path,path);
  return readFile(path);
 };

 const receipt=await readRun(qualification);
 assert.equal(receipt.state,"finished");assert.equal(receipt.exitCode,0);
 const program="./"+relative(work,join(root,"ifc-"+release+"-qualify")).split(sep).join("/");
 const invocation="repo capacity run --memory=768 -- repo tools exec --light bun -- "+program;
 assert.ok(receipt.command.startsWith(invocation)&&(invocation+".ts --qualify "+registry).startsWith(receipt.command));
 const lines=(await readLog(qualification)).split("\n");
 const marks=lines.flatMap((line,index)=>line.startsWith('{"result":')?[index]:[]);
 assert.equal(marks.length,slices.length);
 const results=slices.map((row,index)=>{
  const mark=marks[index]!;
  const headings=row.files.map(file=>relative(work,join(root,file)).split(sep).join("/") + ":");
  const proof=parseFileEvidence(lines.slice(index?marks[index-1]!+1:0,mark).join("\n"),headings);
  const result={engine:row.engine,files:row.files.length,cases:proof.pass,assertions:proof.assertions};
  assert.deepEqual(JSON.parse(lines[mark]!),{result,registry,pin});
  return result;
 });
 assert.deepEqual(results.map(row=>row.cases),cases);
 const terminals=lines.flatMap((line,index)=>line.startsWith('{"qualified":')?[index]:[]);
 assert.equal(terminals.length,1);assert.ok(terminals[0]!>marks.at(-1)!);
 assert.deepEqual(JSON.parse(lines[terminals[0]!]!),{qualified:results,registry,pin,sourcePin});
 const previous=previousRun,base=await readRun(previous);
 assert.equal(base.state,"finished");assert.equal(base.exitCode,0);
 const accepted=(await readLog(previous)).split("\n").filter(line=>line.startsWith('{"physical":'));
 assert.equal(accepted.length,1);
 assert.equal(JSON.parse(accepted[0]!).physical,checkout);
 assert.equal(JSON.parse(accepted[0]!).pin,prior);

 const raw=await regular(join(generated,"ifc-standalone-"+release+"-plan.json"));
 assert.equal(hash(raw),sourcePin);
 const plan=JSON.parse(raw.toString("utf8")) as Parameters<typeof prepareIfcSourceJournal>[0]["plan"];
 assert.equal(plan.files.length,sourceFiles);
 const before=async()=>{
  await readPinnedStandaloneIfcSite(checkout,prior);
  const updates=await readUpdates();
  assert.equal(await fingerprint(updates),registry);
  return updates;
 };
 const implementation=async()=>hash(JSON.stringify(await Promise.all(
  ["ifc-focused-release.ts","ifc-"+release+"-release.ts","ifc-prepared-release.ts","ifc-prepared-release-owner.ts","ifc-source-stage-journal.ts","ifc-pages-stage-journal.ts",...physicalTests].map(async name=>[name,hash(await regular(join(root,name)))]),
 )));
 const code=await implementation();
 const scope=hash(JSON.stringify({qualification,registry,pin,prior,sourcePin,code,checkout}));
 if(mode==="--preflight"){
  assert.equal(await present(journal),undefined);
  await before();
  console.log(JSON.stringify({preflight:true,scope,results}));
  return;
 }

 const owner=process.env.SEMIO_RUN_ID??"";
 assert.equal(resolve(process.env.SEMIO_RUN_DIRECTORY??""),join(work,".cache/f/runs",owner));
 const verifyOwner=async()=>{
  const run=await readRun(owner);
  assert.ok(run.state==="running"&&run.command.includes(command));
  assert.equal(await implementation(),code);
 };
 await verifyOwner();
 try{await mkdir(journal);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
 assert.equal(await realpath(journal),journal);
 const epoch=await claimIfcReleaseOwner({directory:journal,scope,owner,command,readRun});
 assert.ok(epoch,"A concurrent release process owns this journal");
 const sourceBase={root:work,journal:source,pin:sourcePin};
 const sourceAuthority=await present(source)?{...sourceBase,receipt:hash(await regular(join(source,"source.json")))}:
  await (async()=>{
   const updates=await before();
   return prepareIfcSourceJournal({...sourceBase,plan,readNext:file=>updates.get(resolve(file))!,readPrevious:config.readPrevious});
  })();
 const updateCut=async()=>{
  const rows=await inspectIfcSourceJournal(sourceAuthority);
  assert.equal(rows.length,sourceFiles);
  return new Map(rows.map(row=>[row.target,row.next.toString("utf8")]));
 };
 const verify=async()=>{
  await verifyOwner();
  assert.equal(await fingerprint(await updateCut()),registry);
 };
 await verify();
 let pagesReceipt:string;
 if(await present(pages))pagesReceipt=hash(await regular(join(pages,"ready.json")));
 else{
  await readPinnedStandaloneIfcSite(checkout,prior);
  const temp=await mkdtemp(join(journal,"pages-new-"));
  try{
   const prepared=await preparePagesJournal({checkout,journal:join(temp,"site"),candidate,priorPin:prior,nextPin:pin});
   pagesReceipt=prepared.pin;await rename(prepared.journal,pages);
  }finally{await rm(temp,{recursive:true,force:true});}
 }
 assert.deepEqual(JSON.parse((await regular(join(pages,"ready.json"))).toString("utf8")),{version:1,checkout,priorPin:prior,nextPin:pin});
 await readPinnedStandaloneIfcSite(join(pages,"prior"),prior);
 await readPinnedStandaloneIfcSite(join(pages,"next"),pin);
 console.log(JSON.stringify({prepared:true,scope,epoch:epoch.index,source:sourceAuthority.receipt,pages:pagesReceipt}));
 const expectedAssets=(await readPinnedStandaloneIfcSite(candidate,pin)).size;
 const published=await publishIfcPreparedRelease({
  source:sourceAuthority,pages:{checkout,journal:pages,pin:pagesReceipt},nextPin:pin,verify,
  rebuild:async()=>{
   const dir=await mkdtemp(join(journal,"ordinary-")),site=join(dir,"site");
   try{
    await invoke([resolve(geometry,"../../🧪️prototype/build.ts"),site]);
    return (await inspectStandaloneIfcPages(site)).sha256;
   }finally{await rm(dir,{recursive:true,force:true});}
  },
  checkPhysical:async()=>{
   console.log(JSON.stringify({staged:checkout,pin,results}));
   const run=Bun.spawn(["repo","capacity","run","--memory=768","--","repo","tools","exec","--light","bun","--","test",...physicalTests.map(name=>join(root,name))],{
    env:{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:pin,IFC_DISTINCT_ENGINE:"chromium"},
    stdout:"inherit",stderr:"inherit",
   });
   assert.equal(await run.exited,0);
  },
 });
 assert.equal(published.assets,expectedAssets);
 console.log(JSON.stringify({physical:checkout,pin,results,scope,epoch:epoch.index}));
}
