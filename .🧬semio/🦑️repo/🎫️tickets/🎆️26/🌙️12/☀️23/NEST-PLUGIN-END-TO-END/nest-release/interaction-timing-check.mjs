import assert from 'node:assert/strict';
import { startInteractionTiming, stopInteractionTiming } from './interaction-timing.mjs';
const original = Object.fromEntries(['window','performance','PerformanceObserver','requestAnimationFrame'].map(key => [key, Object.getOwnPropertyDescriptor(globalThis,key)]));
let now=10, observers=[];
class Observer {
  static supportedEntryTypes=['longtask','event','resource'];
  constructor(callback){this.callback=callback;this.pending=[];observers.push(this)}
  observe(options){this.options=options}
  takeRecords(){return this.pending.splice(0)}
  disconnect(){this.disconnected=true}
  emit(entries){this.callback({getEntries:()=>entries})}
}
try {
  Object.defineProperty(globalThis,'window',{value:{},configurable:true});
  Object.defineProperty(globalThis,'performance',{value:{now:()=>now,timeOrigin:1000},configurable:true});
  Object.defineProperty(globalThis,'PerformanceObserver',{value:Observer,configurable:true});
  Object.defineProperty(globalThis,'requestAnimationFrame',{value:fn=>fn(),configurable:true});
  const page={evaluate:fn=>fn()};
  await startInteractionTiming(page);
  assert.equal(observers[1].options.durationThreshold,16);
  observers[0].emit([{entryType:'longtask',startTime:9,duration:90},{entryType:'longtask',startTime:12,duration:60}]);
  observers[1].emit([{entryType:'event',startTime:11,duration:32,processingStart:19},{entryType:'event',startTime:20,duration:48,processingStart:23}]);
  observers[0].pending.push({entryType:'longtask',startTime:30,duration:75},{entryType:'longtask',startTime:40,duration:100});
  now=40;const result=await stopInteractionTiming(page);
  assert.equal(result.startMs,10);assert.equal(result.endMs,40);assert.equal(result.durationMs,30);
  assert.deepEqual(result.longtask,{count:2,maximumDurationMs:75});
  assert.deepEqual(result.event,{count:2,maximumDurationMs:48,maximumInputDelayMs:8});
  assert.ok(observers.every(row=>row.disconnected));assert.equal(window.__semioInteractionTiming,undefined);
  observers=[];Observer.supportedEntryTypes=[];now=50;await startInteractionTiming(page);now=55;
  const unavailable=await stopInteractionTiming(page);assert.deepEqual(unavailable.unavailableEntryTypes,['longtask','event']);assert.equal(unavailable.event.count,0);
  console.log('Synthetic observer model checks interaction bounds, aggregate counts, delivery flush and unsupported types.');
} finally { for(const [key,descriptor] of Object.entries(original)) descriptor ? Object.defineProperty(globalThis,key,descriptor) : delete globalThis[key]; }
