import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import Ajv from 'ajv';
import {JSDOM} from 'jsdom';
import {keyboardEscapeJourneyV1,keyboardEscapeSelectorsV1} from './keyboard-escape-dec30.mjs';
const fixture=JSON.parse(await readFile(new URL('./keyboard-escape-dec30.json',import.meta.url)));
const schema=JSON.parse(await readFile(new URL('./keyboard-escape-dec30.schema.json',import.meta.url)));
test('keyboard draft cancellation preserves prior undo and redo',async()=>{
 assert(new Ajv().validate(schema,fixture));const events=[],counts=[0,1,1,0,1];
 await keyboardEscapeJourneyV1({phase:async name=>events.push(name),press:async key=>events.push(key),layers:async n=>{events.push('layers:'+n);assert.equal(n,counts.shift());}},fixture,'Control');
 assert.deepEqual(events,['baseline','layers:0','commit',...fixture.initial,'layers:1','draft',...fixture.draft,'layers:1','undo','Control+z','layers:0','redo','Control+Shift+z','layers:1']);
 assert.equal(fixture.draft.filter(k=>k==='Enter').length,2);assert.equal(fixture.draft.at(-1),'Escape');
});
test('rejects a draft that was committed or an unrelated undo',async()=>{
 for(const counts of [[0,1,2],[0,1,1,1]]){let i=0;await assert.rejects(keyboardEscapeJourneyV1({phase:async()=>{},press:async()=>{},layers:async n=>assert.equal(counts[i++],n)},fixture,'Meta'));}
});
test('selectors identify the Draw canvas and status contract',()=>{
 const doc=new JSDOM('<div data-surface-role="editor"><div data-ui-node-key="drawing.play.composite"><canvas></canvas></div><div data-drawing-surface></div></div><button id="pen"></button><div id="drawing-composite"><div data-slot="engagement-status">1 layer · 0 selected</div></div>').window.document;
 for(const value of Object.values(keyboardEscapeSelectorsV1))assert.equal(doc.querySelectorAll(value).length,1);
});
