import { JSDOM } from 'jsdom'; import assert from 'node:assert/strict';
const win=new JSDOM('').window, ns='http://schemas.openxmlformats.org/spreadsheetml/2006/main';
const document=new win.DOMParser().parseFromString('<worksheet xmlns="'+ns+'"><c t="s"><v> 3 </v><v xmlns="urn:foreign">bad</v></c><c><v>bad</v></c></worksheet>','application/xml');
const cells=[...document.getElementsByTagNameNS(ns,'c')];const value=cells[0].getElementsByTagNameNS(ns,'v')[0]; value.appendChild(document.createTextNode('4'));
const changed=[];for(const cell of cells){if(cell.getAttribute('t')!=='s')continue;for(const child of cell.childNodes){if(child.nodeType!==1||child.namespaceURI!==ns||child.localName!=='v')continue;for(const [index,text] of [...child.childNodes].entries()){if(text.nodeType!==3)continue;const original=text.data.trim();assert.match(original,/^\+?\d+$/);const next=(BigInt(original)+1n).toString();changed.push([index,next]);}}}
assert.deepEqual(changed,[[0,'4'],[1,'5']]);assert.equal(cells[0].getElementsByTagNameNS('urn:foreign','v')[0].textContent,'bad');
console.log('PASS independent namespace and fragmented references');
