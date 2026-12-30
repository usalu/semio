import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test} from 'node:test';
import Ajv from 'ajv';
import {JSDOM} from 'jsdom';
import {svgTextPathOracleV1,svgTextPathInputV1} from './svg-textpath-dec30.mjs';
const spec=JSON.parse(await readFile(new URL('./svg-textpath-dec30.json',import.meta.url)));
const schema=JSON.parse(await readFile(new URL('./svg-textpath-dec30.schema.json',import.meta.url)));
const fixture=JSON.parse(await readFile('✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🧫️fixtures/🧵️text-path/🔣️.json'));
test('native synthetic import fixture preserves linked editable text',()=>{
 assert(new Ajv().validate(schema,spec));assert.equal(fixture.content,spec.content);assert.equal(fixture.startOffset,spec.startOffset);const svg=svgTextPathInputV1(fixture);
 const result=svgTextPathOracleV1(svg,spec);assert.equal(result.text,spec.content);assert.equal(result.startOffset,spec.startOffset);
 const doc=new JSDOM(svg,{contentType:'image/svg+xml'}).window.document;assert.equal(doc.querySelector('textPath').textContent,spec.content);
 for(const damaged of [svg.replace('>Hi</textPath>','>Bye</textPath>'),svg.replace('href="#draw-baseline-0"','href="#missing"'),svg.replace('startOffset="30"','startOffset="33"'),svg.replace('M0 50L100 50',''),svg.replace('M0 50L100 50','M0 50L0 50')])assert.throws(()=>svgTextPathOracleV1(damaged,spec));
});
