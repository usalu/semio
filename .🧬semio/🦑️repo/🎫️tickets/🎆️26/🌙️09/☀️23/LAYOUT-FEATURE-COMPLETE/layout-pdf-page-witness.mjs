/** 📑️ Wraps a PDF page dictionary and content stream for independent reader tests. */
export function pdfPageWitness(dictionary, stream) {
  const rows = [
    "<< /Type /Catalog /Pages 2 0 R >>",
    "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    "<< /Type /Page /Parent 2 0 R /Resources << >> /Contents 4 0 R " + dictionary + " >>",
    "<< /Length " + Buffer.byteLength(stream) + " >>\nstream\n" + stream + "endstream",
  ];
  let bytes = "%PDF-1.4\n";
  const offsets = [];
  for (const [index, row] of rows.entries()) {
    offsets.push(Buffer.byteLength(bytes));
    bytes += `${index + 1} 0 obj\n${row}\nendobj\n`;
  }
  const start = Buffer.byteLength(bytes);
  bytes += "xref\n0 5\n0000000000 65535 f \n";
  bytes += offsets.map(offset => `${String(offset).padStart(10, "0")} 00000 n \n`).join("");
  return Buffer.from(bytes + `trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n${start}\n%%EOF\n`);
}
