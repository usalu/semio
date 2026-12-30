import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { firstPencilMetricsV1, firstPencilDocumentV1, firstPencilGestureV1, firstPencilStylesV1 } from "./first-pencil-phases-dec30.mjs";
const fixture=JSON.parse(await readFile(new URL("./first-pencil-phases-dec30.json",import.meta.url),"utf8"));
test("separates browser visibility from driver gesture and publication clocks",async()=>{
 const schema=JSON.parse(await readFile(new URL("./first-pencil-phases-dec30.schema.json",import.meta.url),"utf8"));assert.equal(new Ajv().validate(schema,fixture),true);
 assert.deepEqual(firstPencilMetricsV1(fixture.phases,fixture.browserClock),fixture.expected);
 const bad=structuredClone(fixture.phases);bad[6].elapsedMs=199;assert.throws(()=>firstPencilMetricsV1(bad,fixture.browserClock),/phase order/);
 assert.throws(()=>firstPencilMetricsV1(fixture.phases,{...fixture.browserClock,visibleEditorMs:null}),/visible editor/);
});

test('requires one live visible navigation and the same measured document',()=>{
 const document=fixture.document;
 assert.doesNotThrow(()=>firstPencilDocumentV1(document));
 for(const change of [{navigations:2},{endTimeOrigin:1235},{visibilityState:'hidden'},{navigationType:'reload'},{devicePixelRatio:0},{viewport:{width:0,height:1000}}])assert.throws(()=>firstPencilDocumentV1({...document,...change}));
});
test('first edit brackets actual down, movement, release and projected layer',async()=>{
 const events=[],press={move:async (point,steps)=>events.push(['move',point,steps??null]),down:async()=>events.push('down'),up:async()=>events.push('up'),layers:async n=>events.push(['layers',n]),note:async n=>events.push(n)};
 await firstPencilGestureV1(press,fixture.gesture.points);
 assert.deepEqual(events,fixture.gesture.events);
 await assert.rejects(firstPencilGestureV1(press,[[1,2],[1,2]]));
 const failed=[];await assert.rejects(firstPencilGestureV1({...press,move:async(point)=>{failed.push('move');if(failed.length===2)throw Error('move failed');},up:async()=>failed.push('up'),note:async()=>{}},[[1,2],[4,5]]),/move failed/);assert.deepEqual(failed,['move','move','up']);
});

test('requires source-backed styles at the first editor frame and counts stylesheet requests',()=>{
 const result=firstPencilStylesV1(fixture.style.sample,fixture.style.requests);assert.deepEqual(result,fixture.style.expected);
 assert.equal(firstPencilStylesV1(fixture.style.sample,[...fixture.style.requests,fixture.style.requests[0]]).requestsObserved,3);
 for(const sample of [{...fixture.style.sample,position:'static'},{...fixture.style.sample,containerType:'normal'},{...fixture.style.sample,activeSheets:0},{...fixture.style.sample,timingBufferFull:true}])assert.throws(()=>firstPencilStylesV1(sample,fixture.style.requests));
 assert.throws(()=>firstPencilStylesV1(fixture.style.sample,fixture.style.requests,true),/overflow/);
});

test('independent DOM style computation agrees with the frame fixture',()=>{
 const dom=new JSDOM('<style>.semio-canvas-2d-host { position: relative; container-type: size; }</style><div class="semio-canvas-2d-host" data-drawing-surface><canvas></canvas></div>');
 const surface=dom.window.document.querySelector('[data-drawing-surface]'),style=dom.window.getComputedStyle(surface);
 assert.equal(style.position,fixture.style.sample.position);assert.equal(style.getPropertyValue('container-type'),fixture.style.sample.containerType);assert.equal(dom.window.document.styleSheets.length,fixture.style.sample.activeSheets);
});
