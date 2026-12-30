import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
import * as pdfjs from '../../../../../../../node_modules/pdfjs-dist/legacy/build/pdf.mjs';

const dir = new URL('./🗑️generated/tender-pdf-proof/', import.meta.url);
const source = await readFile(new URL('document.json', dir));
for (const name of ['en.pdf', 'de.pdf']) {
  const data = new Uint8Array(await readFile(new URL(name, dir)));
  const doc = await pdfjs.getDocument({data, useSystemFonts: false}).promise;
  assert.ok(doc.numPages > 1);
  const pages = [];
  for (let i = 1; i <= doc.numPages; i++) pages.push((await (await doc.getPage(i)).getTextContent()).items.map(item => item.str).join(' '));
  const text = pages.join(' ').replace(/\s+/g, ' ');
  assert.ok(text.includes('Änderung — façade'));
  assert.equal((text.match(/Long special description/g) ?? []).length, 250);
  assert.ok(text.includes(name === 'en.pdf' ? 'Total' : 'Gesamt'));
  const attachments = await doc.getAttachments();
  if (name === 'en.pdf') {
    assert.deepEqual(Buffer.from(attachments['tendering.json'].content), source);
    assert.deepEqual(Buffer.from(attachments['tender-original.source'].content), Buffer.from([115,111,117,114,99,101,0,98,121,116,101,115,255]));
  } else assert.equal(attachments, null);
  await doc.destroy();
}
console.log('PDF.js verified text, pagination and exact opt-in attachments');
