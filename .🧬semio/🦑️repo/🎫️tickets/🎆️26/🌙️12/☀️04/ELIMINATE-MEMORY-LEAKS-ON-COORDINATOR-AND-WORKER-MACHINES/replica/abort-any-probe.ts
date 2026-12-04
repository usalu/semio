/** 🔗️ Counts the AbortSignal objects Bun keeps alive after 20 000 composites `AbortSignal.any` on one long-lived signal: without a listener, with a listener and fired, with a listener and never fired. */
import {heapStats} from "bun:jsc";
const live=()=>{Bun.gc(true);return heapStats().objectTypeCounts.AbortSignal??0;},outer=new AbortController();
let before=live();
for(let i=0;i<20000;i++){const own=new AbortController();AbortSignal.any([outer.signal,own.signal]);}
console.log("no-listener",live()-before);before=live();
for(let i=0;i<20000;i++){const own=new AbortController(),any=AbortSignal.any([outer.signal,own.signal]);any.addEventListener("abort",()=>{});own.abort();}
console.log("listener-fired",live()-before);before=live();
for(let i=0;i<20000;i++){const own=new AbortController(),any=AbortSignal.any([outer.signal,own.signal]);any.addEventListener("abort",()=>{});}
console.log("listener-unfired",live()-before);
