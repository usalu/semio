import { JSDOM } from 'jsdom'; import assert from 'node:assert/strict';
const window=new JSDOM('').window; const parser=new window.DOMParser(); const serializer=new window.XMLSerializer();
const doc=parser.parseFromString('<s:c xmlns:s="urn:sheet" r="C1" s:flag="x" style="7">payload</s:c>','application/xml');
const source=doc.documentElement; const child=source.firstChild; const removed=source.cloneNode(true); removed.removeAttribute('r');
assert.equal(serializer.serializeToString(removed),'<s:c xmlns:s="urn:sheet" s:flag="x" style="7">payload</s:c>');
const restored=doc.createElementNS('urn:sheet','s:c'); restored.setAttributeNS('http://www.w3.org/2000/xmlns/','xmlns:s','urn:sheet'); restored.setAttribute('r','C1'); restored.setAttributeNS('urn:sheet','s:flag','x'); restored.setAttribute('style','7'); restored.appendChild(doc.createTextNode('payload'));
assert.equal(serializer.serializeToString(restored),serializer.serializeToString(source)); assert.equal(source.firstChild,child); assert.equal(source.prefix,'s');
console.log('PASS XML prefix, attribute removal and ordered restoration');
