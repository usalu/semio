/** 🏷️ Checks a selected public project against the same issued Graph admission and retained owner. */
import {expect} from "bun:test";
import {readFile,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {invokePinnedGraph} from "./verify-public-pinned-catalogue.ts";

export const pinnedProjectMarker="graph.native-pinned-project.ingress-served";
export const pinnedProjectCommand=["--tool=semio","show","project","app","--json"] as const;

type Pin={path:string;digest:string};

export async function assertPinnedProject(root:string,candidate:string,retained:string,environment:NodeJS.ProcessEnv,pin:Pin,project:unknown,notice:(language:string)=>string){
 const expected=JSON.stringify(project,null,2)+"\n",samples=[];
 for(const [index,language] of ["en","de"].entries()){
  const args=index===0?pinnedProjectCommand:pinnedProjectCommand.slice(0,-1);
  const invoke=(binary:string)=>invokePinnedGraph(root,binary,args,language,environment,pin);
  const first=await invoke(index===0?retained:candidate),second=await invoke(index===0?candidate:retained);
  const [reference,native]=index===0?[first,second]:[second,first];
  expect(reference.code,reference.notes).toBe(0);expect(native.code,native.notes).toBe(0);
  expect(reference.output).toBe(expected);expect(native.output).toBe(expected);
  expect(reference.notes).toContain(notice(language));expect(native.notes).toContain(notice(language));
  expect(reference.notes).toContain("door.runtime");expect(reference.notes).not.toContain(pinnedProjectMarker);
  expect(native.notes).toContain(pinnedProjectMarker);expect(native.notes).not.toContain("door.runtime");
  expect(native.notes).not.toContain("source.materialized");
  samples.push({language,capturedMs:reference.milliseconds,nativeMs:native.milliseconds});
 }
 console.log(JSON.stringify({pairedPinnedProject:samples}));
 const foreign=await invokePinnedGraph(root,candidate,["--tool=semio","show","project","lib","--json"],"en",environment,pin);
 expect(foreign.code,foreign.notes).toBe(1);expect(foreign.output).toBe("");
 expect(foreign.notes).not.toContain(pinnedProjectMarker);expect(foreign.notes).toContain("Original selected build graph admission required");
 const close=join(root,"📋️build-owners.json"),bytes=await readFile(close),registry=JSON.parse(bytes.toString("utf8"));
 try{
  await writeFile(close,JSON.stringify({...registry,owners:registry.owners.filter((owner:{name:string})=>owner.name!=="app")}));
  const removed=await invokePinnedGraph(root,candidate,pinnedProjectCommand,"en",environment,pin);
  expect(removed.code,removed.notes).toBe(1);expect(removed.output).toBe("");
  expect(removed.notes).not.toContain(pinnedProjectMarker);expect(removed.notes).toContain("Unknown build project: app");
 }finally{await writeFile(close,bytes);}
 const record=JSON.parse(await readFile(pin.path,"utf8")).dependencies[0];
 const path=join(dirname(pin.path),record+".gz"),original=await readFile(path),damaged=Buffer.from(original);damaged[damaged.length-1]^=1;
 try{
  await writeFile(path,damaged);
  const rejected=await invokePinnedGraph(root,candidate,pinnedProjectCommand,"de",environment,pin);
  expect(rejected.code,rejected.notes).toBe(1);expect(rejected.output).toBe("");expect(rejected.notes).not.toContain(pinnedProjectMarker);
  expect(rejected.notes).toContain("Graph record content differs from its name");
 }finally{await writeFile(path,original);}
 const restored=await invokePinnedGraph(root,candidate,pinnedProjectCommand,"de",environment,pin);
 expect(restored.code,restored.notes).toBe(0);expect(restored.output).toBe(expected);expect(restored.notes).toContain(pinnedProjectMarker);
}
