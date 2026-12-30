import assert from "node:assert/strict";

export const releaseRunId = /^\d{8}T\d{9}Z-[1-9]\d{0,9}-[a-z0-9]{6}$/u;
type Cut = Readonly<{cancellationRun:string;editorRun:string;lockRun:string;preparationRun:string;managedRun:string}>;
const prefix="[jack-current-landing] ";

/** 🧾 Records which completed native test runs preceded the successful live landing. */
export function releaseRunCutLine({cancellationRun,editorRun,lockRun,preparationRun,managedRun}:Cut):string{
 const cut={cancellationRun,editorRun,lockRun,preparationRun,managedRun},ids=Object.values(cut);
 for(const id of ids)assert.match(id,releaseRunId);
 assert.equal(new Set(ids).size,ids.length);
 return prefix+JSON.stringify(cut);
}

/** 🔏 Requires the unique exact test cut in the completed landing's output. */
export function requireReleaseRunCut(log:string,cut:Cut):Cut{
 assert.deepEqual(log.split(/\r?\n/u).filter(line=>line.startsWith(prefix)),[releaseRunCutLine(cut)]);
 return cut;
}

type ContinuationCut = Cut & Readonly<{landingRun:string}>;
const continuationPrefix="[jack-release-continuation] ";

/** 🔗 Records the exact landed source and preparation bound to the descriptor continuation. */
export function releaseContinuationCutLine({landingRun,cancellationRun,editorRun,lockRun,preparationRun,managedRun}:ContinuationCut):string{
 const cut={landingRun,cancellationRun,editorRun,lockRun,preparationRun,managedRun};
 const ids=Object.values(cut);
 for(const id of ids)assert.match(id,releaseRunId);
 assert.equal(new Set(ids).size,ids.length);
 return continuationPrefix+JSON.stringify(cut);
}

/** 🪪 Requires the continuation's complete predecessor cut beyond the command record prefix. */
export function requireContinuationCut(log:string,cut:ContinuationCut):ContinuationCut{
 const lines=log.split(/\r?\n/u).filter(line=>line.startsWith(continuationPrefix));
 assert.deepEqual(lines,[releaseContinuationCutLine(cut)]);
 return cut;
}

export const releasePreparationStages = Object.freeze(["mm","nn","mp","r","ne"] as const);

/** 🚚 Requires every member to have landed and published in the unique native batch result. */
function requireBatchLog(log:string,ids:readonly string[]){
 const reports=[...log.matchAll(/^\{\r?\n  "version": 1,\r?\n  "status": .*?^\}/gmsu)]
  .map(([text])=>JSON.parse(text))
  .filter(row=>row.version===1&&Array.isArray(row.landed)&&Array.isArray(row.results));
 assert.equal(reports.length,1,"Expected one native batch result");
 const report=reports[0];
 assert.equal(report.status,"landed");
 assert.deepEqual(report.landed,ids);
 assert.deepEqual(report.left,[]);
 assert.deepEqual(report.results.map(({id,status,unpublished}:Readonly<{id:string;status:string;unpublished?:readonly string[]}>)=>[id,status,unpublished??[]]),ids.map(id=>[id,"landed",[]]));
 return report;
}

/** 🧰️ Verifies the guide, accessibility, transport and exporter landed together. */
export function requirePreparationBatchLog(log:string):readonly string[]{
 requireBatchLog(log,releasePreparationStages);
 return releasePreparationStages;
}

type BatchEntry=Readonly<{path:string;op:string;base:string|null;after:string|null}>;
type PreparationMember=Readonly<{id:string;entries:readonly BatchEntry[]}>;

/** 🧰️ Verifies the exact committed before and after rows of every native preparation stage. */
export function requireCommittedPreparationBatchV1(log:string,expected:readonly PreparationMember[]):readonly string[]{
 const ids=expected.map(member=>member.id);
 assert(ids[3]==="r"||ids[3]==="r2");
 assert.deepEqual(ids,["mm","nn","mp",ids[3],"ne"]);
 const report=requireBatchLog(log,ids);
 const project=(rows:readonly BatchEntry[])=>{
  assert(rows.length>0&&new Set(rows.map(row=>row.path)).size===rows.length);
  return rows.map(({path,op,base,after})=>({path,op,base,after})).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
 };
 for(const [index,member] of expected.entries()){
  const actual=report.results[index];
  assert.equal(actual.mode,"land",member.id);
  assert.equal(actual.landings,true,member.id);
  assert(typeof actual.rollback==="string"&&actual.rollback.length>0,member.id);
  assert(Array.isArray(actual.entries),member.id);
  assert.deepEqual(project(actual.entries),project(member.entries),member.id);
 }
 return ids;
}

/** 📦 Requires exactly one native batch landing and returns its successful stage result. */
export function requireSingleLandedBatchV1(log:string,stage:string):{
 id:string;status:"landed";entries:readonly {path:string;op:string;base:string|null;after:string|null}[];
}{
 assert(/^[a-z][a-z0-9]{0,15}$/u.test(stage));
 const report=requireBatchLog(log,[stage]);
 const result=report.results[0];
 assert.equal(result.mode,"land");
 assert.equal(result.landings,true,"The native stage has no committed landing record");
 assert(typeof result.rollback==="string"&&result.rollback.length>0,"The native stage has no rollback point");
 assert(Array.isArray(result.entries)&&result.entries.length>0,"The native stage has no landed entries");
 return result;
}

export const managedSourcePins = Object.freeze({
 stage:"nz",
 manifest:"08d8721b7555d98b18dc6d58469291ae5ee115f2500379f00913c83229ced2d0",
 inventory:"dc67e52f81bab1fc67cf2f76aeaa4c5afb4829f9e2ce5ed1ced6e9c6c0ee76f4",
});
const managedPrefix="[jack-managed-source] ";

/** 📋️ Identifies the exact checked source and its completed preparation batch. */
export function managedSourceCutLine(preparationRun:string):string{
 assert.match(preparationRun,releaseRunId);
 return managedPrefix+JSON.stringify({...managedSourcePins,preparationRun});
}

/** 🪪 Requires one complete managed source proof tied to the selected batch. */
export function requireManagedSourceCut(log:string,preparationRun:string):string{
 assert.deepEqual(log.split(/\r?\n/u).filter(line=>line.startsWith(managedPrefix)),[managedSourceCutLine(preparationRun)]);
 return preparationRun;
}

const coreLinkPrefix="[jack-core-steady-release] ";
type CoreLink=Readonly<{o1Run:string;producerRun:string}>;

/** 🔗 Records the actual native baseline and checked core successor in the descriptor continuation. */
export function coreSteadyReleaseLineV1({o1Run,producerRun}:CoreLink):string{
 assert.match(o1Run,releaseRunId);
 assert.match(producerRun,releaseRunId);
 assert.notEqual(o1Run,producerRun);
 return coreLinkPrefix+JSON.stringify({o1Run,producerRun});
}

/** 📜 Requires one canonical link after both successful supervised children. */
export function requireCoreSteadyReleaseLinkV1(log:string):CoreLink{
 const lines=log.split(/\r?\n/u),markers=lines.filter(line=>line.startsWith(coreLinkPrefix));
 assert.equal(markers.length,1,"Expected one core successor link");
 const marker=markers[0]!,link:CoreLink=JSON.parse(marker.slice(coreLinkPrefix.length));
 assert.equal(marker,coreSteadyReleaseLineV1(link));
 const starts=(id:string)=>lines.map((line,index)=>line.startsWith("Run "+id+": output and log ") ? index : -1).filter(index=>index>=0);
 const ends=(id:string)=>lines.map((line,index)=>line.startsWith("Run "+id+" ended with exit code 0:") ? index : -1).filter(index=>index>=0);
 let previous=-1;
 for(const id of [link.o1Run,link.producerRun]){
  const started=starts(id),finished=ends(id);
  assert.equal(started.length,1,id);
  assert.equal(finished.length,1,id);
  assert(previous<started[0]!&&started[0]!<finished[0]!&&finished[0]!<lines.indexOf(marker),id);
  previous=finished[0]!;
 }
 return link;
}

const openingLinkPrefix="[jack-opening-retirement-release] ";
type OpeningLink=Readonly<{o1Run:string;coreRun:string;producerRun:string}>;

/** 🔗 Records the committed actor-opening successor before descriptor capture. */
export function openingRetirementReleaseLineV1({o1Run,coreRun,producerRun}:OpeningLink):string{
 const ids=[o1Run,coreRun,producerRun];
 for(const id of ids)assert.match(id,releaseRunId);
 assert.equal(new Set(ids).size,ids.length);
 return openingLinkPrefix+JSON.stringify({o1Run,coreRun,producerRun});
}

/** 🪪 Binds the opening successor to the core receipt and the later descriptor launch. */
export function requireOpeningRetirementReleaseLinkV1(log:string,descriptorRun?:string):OpeningLink{
 const lines=log.split(/\r?\n/u),markers=lines.filter(line=>line.startsWith(openingLinkPrefix));
 assert.equal(markers.length,1,"Expected one actor-opening successor link");
 const marker=markers[0]!,link:OpeningLink=JSON.parse(marker.slice(openingLinkPrefix.length));
 assert.equal(marker,openingRetirementReleaseLineV1(link));
 const core=requireCoreSteadyReleaseLinkV1(log);
 assert.deepEqual(core,{o1Run:link.o1Run,producerRun:link.coreRun});
 const selected=(prefix:string)=>lines.map((line,index)=>line.startsWith(prefix)?index:-1).filter(index=>index>=0);
 const start=selected("Run "+link.producerRun+": output and log ");
 const end=selected("Run "+link.producerRun+" ended with exit code 0:");
 const index=lines.indexOf(marker);
 assert.equal(start.length,1);
 assert.equal(end.length,1);
 assert(lines.indexOf(coreSteadyReleaseLineV1(core))<start[0]!&&start[0]!<end[0]!&&end[0]!<index);
 if(descriptorRun!==undefined){
  assert.match(descriptorRun,releaseRunId);
  assert(![link.o1Run,link.coreRun,link.producerRun].includes(descriptorRun));
  const descriptor=selected("Run "+descriptorRun+": output and log ");
  assert.equal(descriptor.length,1);
  assert(index<descriptor[0]!);
 }
 return link;
}
