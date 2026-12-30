import assert from "node:assert/strict";
import {releaseRunId,requireContinuationCut,releaseContinuationCutLine} from "./release-run-cut";

type Link=Readonly<{o12Run:string;coreRun:string;producerRun:string}>;
const prefix="[jack-r2-opening-release] ";

/** 🔗 Identifies the exact reconciled publication, core land and worker opening producer. */
export function r2OpeningCutLine({o12Run,coreRun,producerRun}:Link):string{
 const ids=[o12Run,coreRun,producerRun];
 for(const id of ids)assert.match(id,releaseRunId);
 assert.equal(new Set(ids).size,ids.length);
 return prefix+JSON.stringify({o12Run,coreRun,producerRun});
}

/** 🪪 Requires each supervised member to finish successfully before the descriptor starts. */
export function requireR2OpeningCut(log:string,descriptor?:string):Link{
 const lines=log.split(/\r?\n/u),markers=lines.filter(line=>line.startsWith(prefix));
 assert.equal(markers.length,1);
 const marker=markers[0]!,link:Link=JSON.parse(marker.slice(prefix.length));
 assert.equal(marker,r2OpeningCutLine(link));
 const indices=(marker:string)=>lines.flatMap((line,index)=>line.startsWith(marker)?[index]:[]);
 let prior=-1;
 for(const id of [link.o12Run,link.coreRun,link.producerRun]){
  const [start,...anotherStart]=indices("Run "+id+": output and log ");
  const [end,...anotherEnd]=indices("Run "+id+" ended with exit code 0:");
  assert(start!==undefined&&end!==undefined&&anotherStart.length===0&&anotherEnd.length===0);
  assert(prior<start&&start<end&&end<lines.indexOf(marker),id);
  prior=end;
 }
 if(descriptor!==undefined){
  assert.match(descriptor,releaseRunId);
  assert(![link.o12Run,link.coreRun,link.producerRun].includes(descriptor));
  const starts=indices("Run "+descriptor+": output and log ");
  assert.equal(starts.length,1);
  assert(lines.indexOf(marker)<starts[0]!);
 }
 return link;
}

type Cut=Parameters<typeof releaseContinuationCutLine>[0]&Readonly<{oldPrepRun:string}>;
const prepPrefix="[jack-r2-preparation-run] ";
/** 📋 Binds the old preparation run even when its authenticated successor supplied the new cut. */
export function r2ContinuationCutLines({oldPrepRun,...cut}:Cut){
 assert.match(oldPrepRun,releaseRunId);
 if(oldPrepRun!==cut.preparationRun)assert(!Object.values(cut).includes(oldPrepRun));
 return [prepPrefix+oldPrepRun,releaseContinuationCutLine(cut)] as const;
}

/** 🧾 Requires one exact reconciled continuation cut in the observed parent log. */
export function requireR2ContinuationCut(log:string,value:Cut){
 const {oldPrepRun,...cut}=value,[line]=r2ContinuationCutLines(value);
 requireContinuationCut(log,cut);
 assert.deepEqual(log.split(/\r?\n/u).filter(row=>row.startsWith(prepPrefix)),[line]);
}
