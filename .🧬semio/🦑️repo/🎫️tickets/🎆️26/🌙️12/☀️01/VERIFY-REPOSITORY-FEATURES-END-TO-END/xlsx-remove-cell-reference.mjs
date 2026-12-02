import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom';
import { zipSync, unzipSync, strToU8, strFromU8 } from 'fflate';
import assert from 'node:assert/strict';

const cases = JSON.parse(readFileSync(fileURLToPath(new URL('./xlsx-remove-cell-path-cases.json', import.meta.url)), 'utf8')).cases;
const window = new JSDOM('').window;
const parser = new window.DOMParser();
const serializer = new window.XMLSerializer();
const ns = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main';
const marker = 'urn:test';
const find = (document, id) => [...document.getElementsByTagNameNS(ns, 'c')].find(cell => cell.getAttributeNS(marker, 'id') === id);
const path = (root, node) => {
    const result = [];
    while (node !== root) {
        const parent = node.parentNode;
        assert.ok(parent);
        result.unshift([...parent.childNodes].indexOf(node));
        node = parent;
    }
    return result;
};
const translate = (original, removed) => {
    const depth = removed.length - 1;
    if (original.length <= depth || !removed.slice(0, depth).every((part, index) => original[index] === part)) return original.slice();
    if (original[depth] === removed[depth]) return null;
    const result = original.slice();
    if (result[depth] > removed[depth]) result[depth]--;
    return result;
};
const packageFor = xml => zipSync({
    '[Content_Types].xml': strToU8('<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>'),
    '_rels/.rels': strToU8('<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>'),
    'xl/workbook.xml': strToU8('<workbook xmlns="' + ns + '" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>'),
    'xl/_rels/workbook.xml.rels': strToU8('<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>'),
    'xl/worksheets/sheet1.xml': strToU8(xml),
});
for (const test of cases) {
    const packageBytes = packageFor(test.xml);
    const source = strFromU8(unzipSync(packageBytes)['xl/worksheets/sheet1.xml']);
    assert.equal(source, test.xml);
    const document = parser.parseFromString(source, 'application/xml');
    assert.equal(document.getElementsByTagName('parsererror').length, 0);
    const root = document.documentElement;
    const baseline = serializer.serializeToString(root);
    const removedCell = find(document, test.remove);
    assert.ok(removedCell);
    const removed = test.dropRow ? removedCell.parentNode : removedCell;
    const removedPath = path(root, removed);
    assert.deepEqual(removedPath, test.removedPath, test.id + ": removed path");
    const parent = removed.parentNode;
    const next = removed.nextSibling;
    const tracked = Object.fromEntries(Object.keys(test.paths).map(id => [id, find(document, id)]));
    for (const [id, expected] of Object.entries(test.paths)) assert.deepEqual(path(root, tracked[id]), expected.before, test.id + ': before ' + id);
    let follower;
    if (test.reanchor) {
        follower = find(document, test.reanchor.id);
        assert.equal(follower.hasAttribute('r'), false);
        follower.setAttribute('r', test.reanchor.reference);
    }
    parent.removeChild(removed);
    for (const [id, expected] of Object.entries(test.paths)) {
        assert.deepEqual(translate(expected.before, removedPath), expected.after, test.id + ': translated ' + id);
        assert.deepEqual(path(root, tracked[id]), expected.after, test.id + ': actual ' + id);
    }
    if (follower) assert.equal(follower.getAttribute('r'), test.reanchor.reference);
    parent.insertBefore(removed, next);
    if (follower) follower.removeAttribute('r');
    assert.equal(serializer.serializeToString(root), baseline, test.id + ': exact DOM inverse');
    for (const [id, expected] of Object.entries(test.paths)) assert.deepEqual(path(root, tracked[id]), expected.before, test.id + ': restored ' + id);
    console.log('PASS ' + test.id);
}
