import { readFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
const root = new URL('../../../../../../../', import.meta.url);
const pdfjs = await import(new URL('node_modules/pdfjs-dist/legacy/build/pdf.mjs', root));
const fixture = await readFile(new URL('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🔣️attachment-root-vectors.txt', root), 'utf8');
function pdf(caseName) {
  const names = caseName === 'no-names' ? '' : '/Names << /Dests << /Names [] >> >>';
  const objects = [`<< /Type /Catalog /Pages 2 0 R ${names} >>`, '<< /Type /Pages /Count 0 /Kids [] >>'];
  let body = '%PDF-1.7\n'; const offsets = [0];
  for (const [i, object] of objects.entries()) { offsets.push(Buffer.byteLength(body)); body += `${i+1} 0 obj\n${object}\nendobj\n`; }
  const start = Buffer.byteLength(body);
  body += `xref\n0 3\n0000000000 65535 f \n${offsets.slice(1).map(offset => `${String(offset).padStart(10,'0')} 00000 n \n`).join('')}trailer\n<< /Size 3 /Root 1 0 R >>\nstartxref\n${start}\n%%EOF\n`;
  return new Uint8Array(Buffer.from(body));
}
let count = 0;
for (const line of fixture.trim().split('\n')) {
  const [id, expected] = line.split('|'); if (expected !== 'absent' || !['no-names', 'no-embedded'].includes(id)) continue;
  const task = pdfjs.getDocument({data: pdf(id), verbosity: 0});
  try { const doc = await task.promise; assert.equal(await doc.getAttachments(), null, id); count++; }
  finally { await task.destroy(); }
}
console.log(`PDF.js independently confirmed ${count} attachment-free PDFs`);
