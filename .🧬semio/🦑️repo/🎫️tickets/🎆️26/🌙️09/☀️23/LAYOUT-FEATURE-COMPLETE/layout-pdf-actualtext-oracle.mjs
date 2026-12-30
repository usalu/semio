/** 🔤️ Checks whether independent PDF readers preserve a full Unicode ActualText replacement. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";

const expected = "Grüße – 東京 – café – 𝄞";
const utf16 = Buffer.from(expected, "utf16le").swap16().toString("hex");
const stream = `/Span << /ActualText <FEFF${utf16}> >> BDC\nBT /F1 14 Tf 3 Tr 20 100 Td (X) Tj ET\nEMC\n`;
const objects = [
  "<< /Type /Catalog /Pages 2 0 R >>",
  "<< /Type /Pages /Count 1 /Kids [3 0 R] >>",
  "<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 4 0 R >> >> /MediaBox [0 0 300 200] /Contents 5 0 R >>",
  "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
  `<< /Length ${stream.length} >>\nstream\n${stream}endstream`,
];
let body = "%PDF-1.7\n";
const points = objects.map((item, index) => {
  const offset = body.length;
  body += `${index + 1} 0 obj\n${item}\nendobj\n`;
  return offset;
});
const xref = body.length;
body += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n`
  + points.map(offset => String(offset).padStart(10, "0") + " 00000 n \n").join("")
  + `trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${xref}\n%%EOF\n`;
const pdf = await getDocument({ data: new Uint8Array(Buffer.from(body, "ascii")), useSystemFonts: true }).promise;
try {
  const content = await (await pdf.getPage(1)).getTextContent();
  const actual = content.items.map(row => row.str ?? "").join("");
  const out = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  mkdirSync(out, { recursive: true });
  const dir = mkdtempSync(join(out, "actual-text-"));
  try {
    const file = join(dir, "text.pdf");
    writeFileSync(file, body);
    const poppler = spawnSync("pdftotext", ["-enc", "UTF-8", file, "-"], { encoding: "utf8" });
    if (poppler.error?.code !== "ENOENT") {
      assert.equal(poppler.status, 0, poppler.stderr);
      assert.equal(poppler.stdout.trim(), expected);
    }
    console.log(JSON.stringify({ expected, pdfjs: actual, poppler: poppler.error ? null : poppler.stdout.trim() }));
  } finally { rmSync(dir, { recursive: true, force: true }); }
} finally { await pdf.destroy(); }
