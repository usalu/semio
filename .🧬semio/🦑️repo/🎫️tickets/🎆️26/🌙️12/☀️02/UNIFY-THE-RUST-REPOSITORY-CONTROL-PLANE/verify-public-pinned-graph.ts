/** 🌐️ Compares whole native Graph output against a physically issued pinned publication. */
import {expect} from "bun:test";
import {createHash} from "node:crypto";
import {lstat,readFile,readdir,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {catalogueCommand,invokePinnedGraph} from "./verify-public-pinned-catalogue.ts";

export const pinnedGraphMarker="graph.native-pinned.ingress-served";
export const pinnedGraphCommand=["--tool=semio","graph","--json"] as const;

type ReportCustody={directory:string;holdWriter():Promise<{release():void}>};
type Pin={path:string;digest:string};
type Graph={projects:unknown;dependencies:unknown;externalNodes?:unknown;[key:string]:unknown};

export async function assertPinnedWholeGraph(root:string,candidate:string,retained:string,environment:NodeJS.ProcessEnv,
 pin:Pin,graph:Graph,notice:(language:string)=>string,custody?:ReportCustody){
 const {projects,dependencies,externalNodes,...header}=graph;
 const expected=JSON.stringify({...header,projects,dependencies,...externalNodes===undefined?{}:{externalNodes}},null,2)+"\n";
 if(process.env.SEMIO_PROOF_PINNED_GRAPH_REPORT){
  const subject=process.env.SEMIO_PROOF_PINNED_SHOW_REPORT;
  const projects=graph.projects as Record<string,{targets:Record<string,unknown>}>;
  const [query,document]=subject==="project"?[["show","project","app"],projects.app]:
   subject==="projects"?[["show","projects"],Object.keys(projects).sort()]:
   subject==="targets"?[["show","targets"],[...new Set(Object.values(projects).flatMap(project=>Object.keys(project.targets)))].sort()]:
   [["graph"],undefined];
  const report=document===undefined?expected:JSON.stringify(document,null,2)+"\n";
  await assertPinnedGraphReport(root,candidate,retained,environment,pin,query,report,notice,custody);
  return;
 }
 const samples=[];
 for(const [index,language] of ["en","de"].entries()){
  const args=index===0?pinnedGraphCommand:pinnedGraphCommand.slice(0,-1);
  const invoke=(binary:string)=>invokePinnedGraph(root,binary,args,language,environment,pin);
  const first=await invoke(index===0?retained:candidate),second=await invoke(index===0?candidate:retained);
  const [reference,native]=index===0?[first,second]:[second,first];
  expect(reference.code,reference.notes).toBe(0);expect(native.code,native.notes).toBe(0);
  expect(reference.output).toBe(expected);expect(native.output).toBe(expected);
  expect(reference.notes).toContain(notice(language));expect(native.notes).toContain(notice(language));
  expect(reference.notes).toContain("door.runtime");expect(reference.notes).not.toContain(pinnedGraphMarker);
  expect(native.notes).toContain(pinnedGraphMarker);expect(native.notes).not.toContain("door.runtime");
  expect(native.notes).not.toContain("source.materialized");
  samples.push({language,capturedMs:reference.milliseconds,nativeMs:native.milliseconds});
 }
 console.log(JSON.stringify({pairedPinnedWholeGraph:samples}));
 const wrong=await invokePinnedGraph(root,candidate,pinnedGraphCommand,"de",environment,{...pin,digest:"0".repeat(64)});
 expect(wrong.code,wrong.notes).toBe(1);expect(wrong.output).toBe("");expect(wrong.notes).not.toContain(pinnedGraphMarker);
 expect(wrong.notes).toContain("Original retained Graph snapshot identity required");
 const manifest=JSON.parse(await readFile(pin.path,"utf8"));
 expect(manifest.externalNodes.length).toBeGreaterThan(1);
 const path=join(dirname(pin.path),manifest.externalNodes.at(-1)+".gz"),original=await readFile(path),damaged=Buffer.from(original);damaged[damaged.length-1]^=1;
 try{
  await writeFile(path,damaged);
  const rejected=await invokePinnedGraph(root,candidate,pinnedGraphCommand,"en",environment,pin);
  expect(rejected.code,rejected.notes).toBe(1);expect(rejected.output).toBe("");expect(rejected.notes).not.toContain(pinnedGraphMarker);
  expect(rejected.notes).toContain("Graph record content differs from its name");
 }finally{await writeFile(path,original);}
 const restored=await invokePinnedGraph(root,candidate,pinnedGraphCommand,"de",environment,pin);
 expect(restored.code,restored.notes).toBe(0);expect(restored.output).toBe(expected);expect(restored.notes).toContain(pinnedGraphMarker);
 const published=await invokePinnedGraph(root,candidate,["--tool=semio","graph","--file=pinned-report.json"],"en",environment,pin);
 expect(published.code,published.notes).toBe(0);expect(published.notes).toContain("door.runtime");
 expect(published.notes).not.toContain(pinnedGraphMarker);
 expect(JSON.parse(await readFile(published.output.trim(),"utf8"))).toEqual(JSON.parse(expected));
}

async function assertPinnedGraphReport(root:string,candidate:string,retained:string,environment:NodeJS.ProcessEnv,
 pin:Pin,query:readonly string[],expected:string,notice:(language:string)=>string,custody?:ReportCustody){
 let path="";
 for(const [index,language] of ["en","de"].entries()){
  const args=["--tool=semio",...query,...(index===0?["--file=pinned-report.json"]:["--file","pinned-report.json"])];
  const mode=process.env.SEMIO_PROOF_PINNED_GRAPH_REPORT;
  const binaries=mode==="baseline"?[retained]:mode==="native"?[candidate]:index===0?[retained,candidate]:[candidate,retained];
  for(const binary of binaries){
   const result=await invokePinnedGraph(root,binary,args,language,environment,pin);
   expect(result.code,result.notes).toBe(0);
   expect(result.notes).toContain(notice(language));
   expect(result.output.trim().endsWith("/reports/pinned-report.json")).toBe(true);
   expect(await readFile(result.output.trim(),"utf8")).toBe(expected);
   const native=binary===candidate&&process.env.SEMIO_PROOF_PINNED_GRAPH_REPORT!=="baseline";
   path=result.output.trim();
   console.log(JSON.stringify({pinnedGraphReport:{query,language,native,milliseconds:result.milliseconds}}));
   expect(result.notes.includes("door.runtime"),result.notes).toBe(!native);
   expect(result.notes.includes("graph.native-pinned-report.ingress-served")).toBe(native);
  }
 }
 if(!custody||process.env.SEMIO_PROOF_PINNED_GRAPH_REPORT==="baseline")return;
 const args=["--tool=semio",...query,"--file=pinned-report.json"];
 const original=await lstat(path,{bigint:true});
 const writer=await custody.holdWriter();
 const child=catalogueCommand(root,candidate,args,"de",environment,pin);
 const stdout=child.stdout.text();
 let notes="";
 const stderr=(async()=>{const decoder=new TextDecoder();for await(const chunk of child.stderr)notes+=decoder.decode(chunk,{stream:true});notes+=decoder.decode();})();
 const queue=join(custody.directory,createHash("sha256").update("build-graph:"+pin.path).digest("hex")+".queue");
 const registered=async()=> {
  for(const name of await readdir(queue).catch(()=>[])){
   const row=await readFile(join(queue,name),"utf8").then(JSON.parse).catch(()=>undefined);
   if(row?.pid===child.pid&&row.mode==="shared")return true;
  }
  return false;
 };
 try{
  const until=performance.now()+8000;
  while(!notes.includes("Warten auf repository-build-reports")&&child.exitCode===null&&performance.now()<until)await Bun.sleep(15);
  expect(notes).toContain("Warten auf repository-build-reports");
  expect(await registered()).toBe(true);
  const interrupted=performance.now();
  child.kill("SIGINT");
  expect(await Promise.race([child.exited,Bun.sleep(3500).then(()=>null)])).toBe(130);
  console.log(JSON.stringify({pinnedGraphReportCancellationMilliseconds:performance.now()-interrupted}));
  expect(await stdout).toBe("");
  await stderr;
  expect(notes).not.toContain("door.runtime");
  expect(notes).not.toContain("graph.native-pinned-report.ingress-served");
  expect(await registered()).toBe(false);
  expect(await readFile(path,"utf8")).toBe(expected);
  const after=await lstat(path,{bigint:true});
  expect([after.dev,after.ino,after.mtimeNs,after.ctimeNs]).toEqual([original.dev,original.ino,original.mtimeNs,original.ctimeNs]);
 }finally{
  writer.release();
  if(child.exitCode===null)child.kill("SIGTERM");
  await child.exited;
 }

}
