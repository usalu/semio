import assert from 'node:assert/strict';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
const root = new URL('../../../../../../../', import.meta.url);
const pdfjs = await import(new URL('node_modules/pdfjs-dist/legacy/build/pdf.mjs', root));
const fixture = JSON.parse(await readFile(new URL('pdf-attachment-copy/cases.json', import.meta.url), 'utf8'));
const shortBody = process.argv.includes('--short-body');
const layoutSource = process.argv.includes('--layout-source');
assert.ok(!(layoutSource && shortBody));
const payload = layoutSource ? await readFile(new URL('🗑️generated/layout-en.json', import.meta.url)) : Buffer.from(shortBody ? '{}' : fixture.pdfBody, 'utf8');
const withParams = process.argv.includes('--params');
const indirectLength = process.argv.includes('--indirect-length');
const visible = process.argv.find(arg => arg.startsWith('--visible='))?.slice(10);
if (visible !== undefined) { assert.ok(indirectLength); assert.ok(['Original', 'Edited'].includes(visible)); }
const objects = [
  Buffer.from('<< /Type /Catalog /Pages 2 0 R /Names << /EmbeddedFiles << /Names [(layout.layout.json) 4 0 R] >> >> >>'),
  Buffer.from('<< /Type /Pages /Count 0 /Kids [] >>'),
  Buffer.from('<< >>'),
  Buffer.from('<< /Type /Filespec /F (layout.layout.json) /EF << /F 5 0 R >> >>'),
  Buffer.concat([Buffer.from(`<< /Type /EmbeddedFile /Subtype /application#2Fjson /Length ${indirectLength ? '6 0 R' : payload.length}${withParams ? ` /Params << /Size ${payload.length} >>` : ''} >>\nstream\n`), payload, Buffer.from('\nendstream')]),
];
if (indirectLength) objects.push(Buffer.from(String(payload.length)));
if (visible !== undefined) {
  const content = Buffer.from(`BT /F1 14 Tf 24 80 Td (${visible}) Tj ET`);
  objects[1] = Buffer.from('<< /Type /Pages /Count 1 /Kids [3 0 R] >>');
  objects[2] = Buffer.from('<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 120] /Resources << /Font << /F1 7 0 R >> >> /Contents 8 0 R >>');
  objects.push(Buffer.from('<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>'));
  objects.push(Buffer.concat([Buffer.from(`<< /Length ${content.length} >>\nstream\n`), content, Buffer.from('\nendstream')]));
}
let parts = [Buffer.from('%PDF-1.7\n')], length = parts[0].length;
const offsets = [0];
for (const [index, object] of objects.entries()) {
  offsets.push(length);
  const part = Buffer.concat([Buffer.from(`${index + 1} 0 obj\n`), object, Buffer.from('\nendobj\n')]);
  parts.push(part); length += part.length;
}
const xref = length;
parts.push(Buffer.from(`xref\n0 ${offsets.length}\n0000000000 65535 f \n${offsets.slice(1).map(offset => `${String(offset).padStart(10, '0')} 00000 n \n`).join('')}trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`));
const pdf = Buffer.concat(parts);
const task = pdfjs.getDocument({ data: new Uint8Array(pdf), verbosity: 0 });
try {
  const doc = await task.promise;
  const file = (await doc.getAttachments())?.['layout.layout.json'];
  assert.ok(file);
  assert.deepEqual(Buffer.from(file.content), payload);
  if (visible !== undefined) {
    const page = await doc.getPage(1);
    assert.equal((await page.getTextContent()).items.map(item => item.str).join(''), visible);
  }
  if (layoutSource) {
    const layout = JSON.parse(Buffer.from(file.content).toString('utf8'));
    const tender = layout.dataFields.entries.find(entry => entry.questionId === 's.tender.tendering');
    assert.equal(JSON.parse(tender.value.value).title, 'Lakeside Pavilion');
  } else if (!shortBody) assert.equal(JSON.parse(Buffer.from(file.content).toString('utf8')).name, 'Mäßige Kosten');
  if (process.argv.includes('--save-fixture')) {
    const directory = new URL('🗑️generated/pdf-attachment-copy/', import.meta.url);
    await mkdir(directory, { recursive: true });
    await writeFile(new URL(`input${layoutSource ? '-layout' : ''}${withParams ? '-params' : ''}${indirectLength ? '-indirect' : ''}${shortBody ? '-small' : ''}${visible ? `-visible-${visible.toLowerCase()}` : ''}.pdf`, directory), pdf);
  }
  console.log(`PDF.js recovered ${payload.length} exact UTF-8 fixture bytes`);
} finally { await task.destroy(); }
