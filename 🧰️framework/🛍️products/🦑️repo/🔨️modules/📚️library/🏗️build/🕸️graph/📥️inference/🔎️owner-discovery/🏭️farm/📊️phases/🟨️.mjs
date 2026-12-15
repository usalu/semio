const MEGABYTE=1048576;

/** 📊️ Profiles the phases of one owner discovery: `mark(phase)` closes the running phase and opens the next, `sample()` raises the peak resident memory of the running phase, `finish()` closes it and answers the phases in order of first appearance, a phase that ran again merged (time summed, peak maximal) as `{phase,milliseconds,peakMegabytes}`. The clock and the resident-memory reading are ports, so the profile is the same in the parent, in a giant's child and in a test.
 * @see ./🧪️tests/🟦️.ts
 * @see ../../🟨️.mjs `discoverBuildOwnerAdmissionFactsV1` (`onOwnerDiscoveryPhase`) */
export function createPhaseProfileV1({now=()=>performance.now(),rss=()=>process.memoryUsage.rss()}={}){
 const merged=new Map();
 let current;
 const close=()=>{
  if(current===undefined)return;
  const peak=Math.max(current.peak,rss()),known=merged.get(current.phase)??{milliseconds:0,peak:0};
  merged.set(current.phase,{milliseconds:known.milliseconds+(now()-current.start),peak:Math.max(known.peak,peak)});
  current=undefined;
 };
 return Object.freeze({
  mark(phase){close();current={phase,start:now(),peak:rss()};},
  sample(){if(current!==undefined)current.peak=Math.max(current.peak,rss());},
  finish(){close();return [...merged].map(([phase,value])=>({phase,milliseconds:Math.round(value.milliseconds),peakMegabytes:Math.round(value.peak/MEGABYTE)}));}
 });
}

/** ⏲️ Samples `profile` every `milliseconds` until the returned function is called, so the peak of a long phase is seen between its marks; the timer never keeps the process alive. */
export function sampleProfileEveryV1(profile,milliseconds){
 const timer=setInterval(()=>profile.sample(),milliseconds);timer.unref?.();
 return ()=>clearInterval(timer);
}
