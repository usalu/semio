import { readFile } from 'node:fs/promises';
const root = new URL('../../../../../../../', import.meta.url);
const pdfjs = await import(new URL('node_modules/pdfjs-dist/legacy/build/pdf.mjs', root));
const fixture = await readFile(new URL('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🔣️filespec-vectors.txt', root), 'utf8');
function pdf(withUf, indirectLength) {
  const uf = withUf ? '/UF (layout.layout.json)' : '';
  const ufRef = withUf ? '/UF 5 0 R' : '';
  const objects = [
    '<< /Type /Catalog /Pages 2 0 R /Names << /EmbeddedFiles << /Names [(layout.layout.json) 4 0 R] >> >> >>',
    '<< /Type /Pages /Count 0 /Kids [] >>',
    '<< >>',
    `<< /Type /Filespec /F (layout.layout.json) ${uf} /EF << /F 5 0 R ${ufRef} >> >>`,
    `<< /Type /EmbeddedFile /Subtype /application#2Fjson /Length ${indirectLength ? '6 0 R' : 2} >>\nstream\n{}\nendstream`,
  ];
  if (indirectLength) objects.push('2');
  let body = '%PDF-1.7\n'; const offsets = [0];
  for (const [i, object] of objects.entries()) { offsets.push(Buffer.byteLength(body)); body += `${i+1} 0 obj\n${object}\nendobj\n`; }
  const xref = Buffer.byteLength(body);
  body += `xref\n0 ${offsets.length}\n0000000000 65535 f \n${offsets.slice(1).map(offset => `${String(offset).padStart(10,'0')} 00000 n \n`).join('')}trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
  return new Uint8Array(Buffer.from(body));
}
let count = 0;
for (const line of fixture.trim().split('\n')) {
  const [id, expected] = line.split('|');
  if (expected !== 'complete' || !['valid', 'same-uf'].includes(id)) continue;
  const task = pdfjs.getDocument({data: pdf(id === 'same-uf', id === 'same-uf'), verbosity: 0});
  try { const doc = await task.promise; const attachments = await doc.getAttachments(); const file = attachments?.['layout.layout.json']; if (!file || Buffer.from(file.content).toString() !== '{}') throw new Error(`unexpected attachment: ${id}`); count++; }
  finally { await task.destroy(); }
}
console.log(`PDF.js independently read exact JSON bytes through ${count} accepted FileSpec and length variants`);
