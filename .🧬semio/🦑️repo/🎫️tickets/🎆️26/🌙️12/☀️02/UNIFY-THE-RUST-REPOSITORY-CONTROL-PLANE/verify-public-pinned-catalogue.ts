/** 🗂️ Compares native and captured public catalogues against one held Graph publication. */
import {expect} from "bun:test";
import {createHash} from "node:crypto";
import {readFile,readdir,writeFile} from "node:fs/promises";
import {delimiter,dirname,join} from "node:path";

const marker="graph.native-pinned-catalogue.ingress-served";
const timeout=60000;
type Environment=NodeJS.ProcessEnv;
type Graph={projects:Record<string,{targets:Record<string,unknown>}>};
type Pin={path:string;digest:string};

export function catalogueCommand(root:string,binary:string,args:readonly string[],language:string,environment:Environment,pin:Pin){
 return Bun.spawn([binary,`--lang=${language}`,...args],{cwd:root,env:{...environment,PATH:[dirname(binary),environment.PATH??""].join(delimiter),
  SEMIO_SCRIPT_PROCESS_INVOCATION:undefined,SEMIO_SCRIPT_PROCESS_OWNER:undefined,SEMIO_HOST_CAPACITY_GRANT:undefined,SEMIO_HOST_CAPACITY_PLAN:undefined,
  SEMIO_RUN_ID:undefined,SEMIO_RUN_DIRECTORY:undefined,
  SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_TOOL_REPO:undefined,
  SEMIO_INPUTS_REQUEST:JSON.stringify(args),SEMIO_BUILD_REUSE_GRAPH:"true",SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest},stdout:"pipe",stderr:"pipe"});
}

export async function invokePinnedGraph(root:string,binary:string,args:readonly string[],language:string,environment:Environment,pin:Pin){
 const started=performance.now(),child=catalogueCommand(root,binary,args,language,environment,pin);
 const retained=binary===environment.SEMIO_PROOF_PINNED_GRAPH_COMPARATOR||binary===environment.SEMIO_PROOF_PINNED_PROJECT_COMPARATOR;
 const allowance=retained&&process.env.SEMIO_PROOF_QUEUE_ALLOWANCE==="1"?120000:timeout;
 const alarm=setTimeout(()=>child.kill("SIGTERM"),allowance);
 try{
  const [code,output,notes]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
  return {code,output,notes,milliseconds:performance.now()-started};
 }finally{clearTimeout(alarm);}
}

export async function assertPinnedCatalogues(root:string,candidate:string,retained:string,environment:Environment,pin:Pin,graph:Graph,notice:(language:string)=>string){
 const sets={projects:Object.keys(graph.projects).sort(),targets:[...new Set(Object.values(graph.projects).flatMap(row=>Object.keys(row.targets)))].sort()};
 const pairs=[["projects","en",true],["targets","de",true],["projects","de",false],["targets","en",false]] as const;
 const samples=[];
 for(const [index,[subject,language,json]] of pairs.entries()){
  const args=["--tool=semio","show",subject,...json?["--json"]:[]],expected=(json?JSON.stringify(sets[subject],null,2):sets[subject].join("\n"))+"\n";
  const compare=(binary:string)=>invokePinnedGraph(root,binary,args,language,environment,pin);
  const first=await compare(index%2===0?retained:candidate),second=await compare(index%2===0?candidate:retained);
  const [reference,native]=index%2===0?[first,second]:[second,first];
  expect(reference.code,reference.notes).toBe(0);expect(native.code,native.notes).toBe(0);
  expect(reference.output).toBe(expected);expect(native.output).toBe(reference.output);
  expect(reference.notes).toContain(notice(language));expect(native.notes).toContain(notice(language));
  expect(reference.notes).toContain("door.runtime");expect(reference.notes).not.toContain(marker);
  expect(native.notes).toContain(marker);expect(native.notes).not.toContain("door.runtime");
  expect(native.notes).not.toContain("source.materialized");
  samples.push({subject,language,json,capturedMs:reference.milliseconds,nativeMs:native.milliseconds});
 }
 console.log(JSON.stringify({pairedPinnedCatalogue:samples}));
 const args=["--tool=semio","show","projects","--json"];
 const wrong=await invokePinnedGraph(root,candidate,args,"de",environment,{...pin,digest:"0".repeat(64)});
 expect(wrong.code,wrong.notes).toBe(1);expect(wrong.output).toBe("");expect(wrong.notes).not.toContain(marker);
 expect(wrong.notes).toContain("Original retained Graph snapshot identity required");
 const record=JSON.parse(await readFile(pin.path,"utf8")).dependencies[0];
 const path=join(dirname(pin.path),record+".gz"),original=await readFile(path),damaged=Buffer.from(original);damaged[damaged.length-1]^=1;
 try{
  await writeFile(path,damaged);
  const refused=await invokePinnedGraph(root,candidate,args,"en",environment,pin);
  expect(refused.code,refused.notes).toBe(1);expect(refused.output).toBe("");expect(refused.notes).not.toContain(marker);
  expect(refused.notes).toContain("Graph record content differs from its name");
 }finally{await writeFile(path,original);}
 const restored=await invokePinnedGraph(root,candidate,args,"en",environment,pin);
 expect(restored.code,restored.notes).toBe(0);expect(restored.output).toBe(JSON.stringify(sets.projects,null,2)+"\n");expect(restored.notes).toContain(marker);
}

export async function assertPinnedCatalogueCancellation(root:string,binary:string,environment:Environment,pin:Pin,directory:string,native=true,command:readonly string[]=["--tool=semio","show","projects","--json"],served=marker){
 const resource="build-graph:"+pin.path,queue=join(directory,createHash("sha256").update(resource).digest("hex")+".queue");
 const existing=new Set(await readdir(queue).catch(()=>[]));
 const child=catalogueCommand(root,binary,command,"de",environment,pin);
 const output=child.stdout.text(),notes=child.stderr.text();
 try{
  const deadline=performance.now()+(native?4500:30000);
  let waiting=false;
  while(!waiting&&performance.now()<deadline&&child.exitCode===null){
   for(const name of await readdir(queue).catch(()=>[])){
    const request=await readFile(join(queue,name),"utf8").then(JSON.parse).catch(()=>undefined);
    if(!existing.has(name)&&request?.mode==="shared"&&(native?request.pid===child.pid:Number.isInteger(request.pid))){waiting=true;break;}
   }
   if(!waiting)await Bun.sleep(15);
  }
  if(!waiting)throw Error("Public child did not queue its real Graph content read: "+(child.exitCode===null?"still running":await notes));
  const started=performance.now();child.kill("SIGINT");
  const alarm=setTimeout(()=>child.kill("SIGTERM"),4500);
  try{
   const [code,body,diagnostic]=await Promise.all([child.exited,output,notes]);
   expect(code,diagnostic).toBe(130);expect(body).toBe("");expect(diagnostic.includes("door.runtime")).toBe(!native);expect(diagnostic).not.toContain(served);
   console.log(JSON.stringify({pinnedCatalogueCancellationMs:performance.now()-started,code,native}));
  }finally{clearTimeout(alarm);}
 }finally{if(child.exitCode===null)child.kill("SIGTERM");await child.exited;}
}
