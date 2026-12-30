import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import Ajv from 'ajv';
import {JSDOM} from 'jsdom';
import {desktopTextArgsV1} from './desktop-text-dec30.mjs';
const fixture=JSON.parse(await readFile(new URL('./desktop-text-dec30.json',import.meta.url)));
const schema=JSON.parse(await readFile(new URL('./desktop-text-dec30.schema.json',import.meta.url)));
const existing=JSON.parse(await readFile('✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.json'));
test('neutral fixture matches existing text content and selectors',()=>{
 assert(new Ajv().validate(schema,fixture));assert.equal(fixture.text,existing.typed);const doc=new JSDOM('<button id="text" aria-pressed="true"></button><textarea data-canvas-text-overlay></textarea>').window.document;assert.equal(doc.getElementById(fixture.toolId).getAttribute('aria-pressed'),'true');assert.equal(doc.querySelectorAll(fixture.overlay).length,1);
});
test('launcher always pins the intended text journey and blank release start',()=>{
 const result=desktopTextArgsV1({origin:'https://example.test/',locale:'en',version:'a'.repeat(64),output:'/tmp/a'});
 assert.deepEqual(result.slice(-9),['--locale','en','--output','/tmp/a','--journey','textInPlace','--release-version','a'.repeat(64),'--blank-start']);
 for(const invalid of [{locale:'xx'},{version:'preview'},{origin:'not-url'},{output:''}])assert.throws(()=>desktopTextArgsV1({origin:'https://example.test/',locale:'en',version:'a'.repeat(64),output:'/tmp/a',...invalid}));
});

test('fixture remains aligned with the executable text journey',async()=>{
 const source=await readFile('✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs','utf8');const start=source.indexOf('async '+fixture.journey+'(draw)'),end=source.indexOf('async brushAndEraser(draw)',start);assert(start>=0&&end>start);const body=source.slice(start,end);
 assert(body.includes(fixture.overlay));assert(body.includes('getElementById("'+fixture.toolId+'")'));assert(body.includes('draw.click(['+fixture.locations.create.join(', ')+'])'));assert(body.includes('draw.at(['+fixture.locations.reopen.join(', ')+'])'));assert(body.includes('draw.counts('+fixture.committedLayers+')'));assert(body.includes('draw.page.keyboard.type(fixture.typed)'));assert(body.includes('draw.page.keyboard.type("'+fixture.replacement+'")'));assert(body.includes('draw.saved()'));
});
