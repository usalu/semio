import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom';
import { zipSync, unzipSync, strToU8, strFromU8 } from 'fflate';
import assert from 'node:assert/strict';

const tests = JSON.parse(readFileSync(fileURLToPath(new URL('./xlsx-insert-cell-path-cases.json', import.meta.url)), 'utf8')).cases;
const window = new JSDOM('').window;
const parser = new window.DOMParser();
const serializer = new window.XMLSerializer();
const ns = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main';
const marker = 'urn:test';
const parse = xml => { const document = parser.parseFromString(xml, 'application/xml'); assert.equal(document.getElementsByTagName('parsererror').length, 0); return document; };
const at = (root, path) => path.reduce((node, index) => { assert.ok(node.childNodes[index]); return node.childNodes[index]; }, root);
const find = (root, id) => [...root.getElementsByTagNameNS(ns, 'c')].find(cell => cell.getAttributeNS(marker, 'id') === id);
const physicalPath = (root, node) => {
    const result = [];
    while (node !== root) { const parent = node.parentNode; assert.ok(parent); result.unshift([...parent.childNodes].indexOf(node)); node = parent; }
    return result;
};
const attrs = node => [...node.attributes].map(attribute => [attribute.namespaceURI, attribute.name, attribute.value]);
const insertion = (document, xml) => document.importNode(parse(xml).documentElement, true);

for (const test of tests) {
    const zip = zipSync({ 'xl/worksheets/sheet1.xml': strToU8(test.xml) });
    const source = strFromU8(unzipSync(zip)['xl/worksheets/sheet1.xml']);
    assert.equal(source, test.xml);
    const document = parse(source);
    const root = document.documentElement;
    const baseline = serializer.serializeToString(root);
    const parent = at(root, test.parentPath);
    assert.ok(test.insertIndex <= parent.childNodes.length);
    const successor = test.unanchorSuccessor && find(root, test.unanchorSuccessor.id);
    const beforeAttrs = successor && attrs(successor);
    if (successor) {
        assert.deepEqual(beforeAttrs.at(-1), [null, 'r', test.unanchorSuccessor.priorReference]);
        assert.equal(successor.getAttribute('r'), test.unanchorSuccessor.priorReference);
    }

    const coldDocument = parse(source);
    const coldRoot = coldDocument.documentElement;
    const coldParent = at(coldRoot, test.parentPath);
    const coldSuccessor = test.unanchorSuccessor && find(coldRoot, test.unanchorSuccessor.id);
    const created = insertion(coldDocument, test.insertXml);
    coldParent.insertBefore(created, coldParent.childNodes[test.insertIndex] ?? null);
    if (coldSuccessor) coldSuccessor.removeAttribute('r');

    function preview(node) {
        const copy = node.cloneNode(false);
        if (node === successor) copy.removeAttribute('r');
        const children = [...node.childNodes];
        for (let index = 0; index <= children.length; index++) {
            if (node === parent && index === test.insertIndex) copy.appendChild(insertion(document, test.insertXml));
            if (index < children.length) copy.appendChild(preview(children[index]));
        }
        return copy;
    }
    const previewRoot = preview(root);
    const coldXml = serializer.serializeToString(coldRoot);
    assert.equal(serializer.serializeToString(previewRoot), coldXml, test.id + ': cold and preview XML');
    assert.equal(serializer.serializeToString(root), baseline, test.id + ': original is unchanged');
    assert.deepEqual(physicalPath(coldRoot, find(coldRoot, 'created')), test.createdPath, test.id + ': cold created path');
    assert.deepEqual(physicalPath(previewRoot, find(previewRoot, 'created')), test.createdPath, test.id + ': preview created path');
    if (successor) {
        const coldAfter = attrs(coldSuccessor);
        const previewAfter = attrs(find(previewRoot, test.unanchorSuccessor.id));
        const expected = beforeAttrs.filter(([uri, name]) => uri !== null || name !== 'r');
        assert.deepEqual(coldAfter, expected, test.id + ': cold narrow attribute change');
        assert.deepEqual(previewAfter, expected, test.id + ': preview narrow attribute change');
        assert.equal(coldSuccessor.textContent, successor.textContent);
    }
    coldParent.removeChild(created);
    if (coldSuccessor) {
        while (coldSuccessor.attributes.length) coldSuccessor.removeAttributeNode(coldSuccessor.attributes[0]);
        for (const [uri, name, value] of beforeAttrs) coldSuccessor.setAttributeNS(uri, name, value);
    }
    assert.equal(serializer.serializeToString(coldRoot), baseline, test.id + ': exact DOM inverse');
    console.log('PASS ' + test.id);
}
