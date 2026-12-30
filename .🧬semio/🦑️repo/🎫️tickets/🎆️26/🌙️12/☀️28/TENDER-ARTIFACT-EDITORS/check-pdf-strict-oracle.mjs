import { readFile } from "node:fs/promises";
const root = new URL("../../../../../../../", import.meta.url);
const pdfjs = await import(new URL("node_modules/pdfjs-dist/legacy/build/pdf.mjs", root));
const vectors = await readFile(new URL("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🔤️text-string/🔣️strict-vectors.txt", root), "utf8");
function pdf(hex) {
  const objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Count 0 /Kids [] >>", `<< /Title <${hex}> >>`];
  let text = "%PDF-1.7\n", offsets = [0];
  for (const [i, object] of objects.entries()) { offsets.push(Buffer.byteLength(text)); text += `${i+1} 0 obj\n${object}\nendobj\n`; }
  const xref = Buffer.byteLength(text);
  text += "xref\n0 4\n0000000000 65535 f \n" + offsets.slice(1).map(offset => `${String(offset).padStart(10,"0")} 00000 n \n`).join("");
  text += `trailer\n<< /Size 4 /Root 1 0 R /Info 3 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
  return new Uint8Array(Buffer.from(text));
}
let count = 0, strict = 0;
for (const line of vectors.trim().split("\n")) {
  const [id, hex, expected, outcome] = line.split("|");
  const bytes = Buffer.from(hex, "hex");
  const encoding = bytes[0] === 0xfe && bytes[1] === 0xff ? "utf-16be" : bytes[0] === 0xff && bytes[1] === 0xfe ? "utf-16le" : bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf ? "utf-8" : null;
  if (encoding !== null) {
    let decoded;
    try { decoded = new TextDecoder(encoding, { fatal: true }).decode(bytes); } catch { decoded = null; }
    const result = decoded === null ? "invalid" : decoded === expected ? "match" : "different";
    if (result !== outcome) throw Error(`${id}: ${result} != ${outcome}`);
    strict++;
  }
  if (outcome !== "match") continue;
  const task = pdfjs.getDocument({data: pdf(hex), verbosity: 0});
  try { const document = await task.promise; const metadata = await document.getMetadata(); if (metadata.info.Title !== expected) throw Error(`${id}: ${metadata.info.Title}`); count++; }
  finally { await task.destroy(); }
}
console.log(`PDF.js independently decoded ${count} valid names; fatal TextDecoder checked ${strict} BOM vectors`);
