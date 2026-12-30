import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
const { JSDOM } = await import(pathToFileURL(resolve('node_modules/jsdom/lib/api.js')).href);

const path = resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/🧪️tests/worksheet-protection.json');
const { cases } = JSON.parse(await readFile(path, 'utf8'));
const parser = new (new JSDOM('').window.DOMParser)();
const namespaces = new Set(['http://schemas.openxmlformats.org/spreadsheetml/2006/main', 'http://purl.oclc.org/ooxml/spreadsheetml/main']);
function protectedCells(xml) {
    const document = parser.parseFromString(xml, 'application/xml');
    if (document.querySelector('parsererror')) throw new Error('invalid XML');
    const root = document.documentElement;
    if (root.localName !== 'worksheet' || !namespaces.has(root.namespaceURI)) throw new Error('invalid worksheet root');
    const elements = Array.from(root.children).filter(element => element.namespaceURI === root.namespaceURI && element.localName === 'sheetProtection');
    if (elements.length > 1) throw new Error('duplicate protection');
    const value = elements[0]?.getAttributeNS(null, 'sheet');
    if (value == null) return false;
    switch (value.replace(/^[ \t\r\n]+|[ \t\r\n]+$/g, '')) {
        case 'true': case '1': return true;
        case 'false': case '0': return false;
        default: throw new Error('invalid boolean');
    }
}
let passed = 0;
for (const test of cases) {
    let actual;
    try { actual = protectedCells(test.xml); } catch { actual = null; }
    if (actual !== test.expected) throw new Error(test.id + ': expected ' + test.expected + ', got ' + actual);
    passed++;
}
console.log('JSDOM XML oracle: ' + passed + '/' + cases.length + ' cases passed');
