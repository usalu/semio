import assert from 'node:assert/strict';
import {JSDOM} from 'jsdom';

/** 🧵️ Reassembles the existing native synthetic SVG text-path fixture. */
export function svgTextPathInputV1(fixture){return '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><g>'+fixture.head+fixture.data+fixture.text+fixture.paint+fixture.tail+'</svg>';}

/** 🔎️ Checks that editable text still references its exported baseline. */
export function svgTextPathOracleV1(input,spec){
 const bytes=typeof input==='string'?new TextEncoder().encode(input):input;assert(bytes.length>0&&bytes.length<=spec.maxBytes,'Invalid SVG size');const source=new TextDecoder('utf-8',{fatal:true}).decode(bytes);
 assert(!/<!DOCTYPE|<\?xml-stylesheet/iu.test(source),'Active XML refused');const doc=new JSDOM(source,{contentType:'image/svg+xml'}).window.document;assert.equal(doc.documentElement.namespaceURI,'http://www.w3.org/2000/svg');assert.equal(doc.querySelectorAll('script,foreignObject').length,0);
 const paths=doc.getElementsByTagNameNS('http://www.w3.org/2000/svg','textPath');assert.equal(paths.length,1,'Expected one text path');const text=paths[0];assert.equal(text.textContent,spec.content);
 const href=text.getAttribute('href')??text.getAttributeNS('http://www.w3.org/1999/xlink','href');assert(href&&/^#[A-Za-z0-9_-]+$/u.test(href),'Expected local baseline reference');const baseline=doc.getElementById(href.slice(1));assert(baseline&&baseline.localName==='path'&&baseline.closest('defs'),'Missing defined baseline');
 const geometry=baseline.getAttribute('d')?.trim(),match=geometry?.match(/^M\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?)[\s,]+([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?)\s*L\s*([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?)[\s,]+([-+]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][-+]?\d+)?)\s*$/iu);assert(match,'Expected the fixture’s simple baseline');const points=match.slice(1).map(Number);assert(points.every(Number.isFinite)&&(points[0]!==points[2]||points[1]!==points[3]),'Degenerate baseline');const startOffset=Number(text.getAttribute('startOffset'));assert.equal(startOffset,spec.startOffset);assert.equal(text.getAttribute('side')??'left',spec.side);
 return {text:text.textContent,startOffset,side:spec.side,baseline:href,geometry};
}
