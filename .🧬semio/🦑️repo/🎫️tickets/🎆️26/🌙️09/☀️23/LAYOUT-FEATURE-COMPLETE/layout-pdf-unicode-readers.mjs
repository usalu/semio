/** 🔤️ Compares complete Layout Unicode mappings in the browser reader and native PDFKit. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";

const nativeProjection = process.argv[2] ? JSON.parse(readFileSync(process.argv[2], "utf8")) : undefined;
const text = "Grüße – 東京 – café – 𝄞";
const font = readFileSync("🧰️framework/🔨️modules/🖼️canvas/🖼️assets/🔤️MapLabelSans.ttf");
const descriptor = "<< /Type /FontDescriptor /FontName /MapLabelSans /Flags 32 /FontBBox [-1400 -500 3200 1900] /ItalicAngle 0 /Ascent 900 /Descent -250 /CapHeight 750 /StemV 80 /FontFile2 10 0 R >>";
const high = value => value.toString(16).toUpperCase();
const unicode = value => Buffer.from(String.fromCodePoint(value), "utf16le").swap16().toString("hex");
const cmap = ({ name, type, space, mappings }) =>
  "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n"
  + `/CIDSystemInfo << /Registry (Adobe) /Ordering (${type === 1 ? "Identity" : "UCS"}) /Supplement 0 >> def\n`
  + `/CMapName /${name} def\n/CMapType ${type} def\n${space.length} begincodespacerange\n`
  + space.map(([first, last]) => `<${first}> <${last}>\n`).join("")
  + "endcodespacerange\n" + mappings + "endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n";
const make = (name, space, code, identity, renderMode, planeSplit = false) => {
  const direct = [...new Set(Array.from(text, scalar => scalar.codePointAt(0)))].map(value =>
    `1 beginbfchar\n<${code(value)}> <${unicode(value)}>\nendbfchar\n`).join("");
  const ranges = [[0, 0xD7FF], [0xE000, 0xFFFF], ...Array.from({ length: 1024 }, (_, n) =>
    [0x10000 + n * 1024, 0x103FF + n * 1024])];
  const encoding = cmap({ name: name + "Encoding", type: 1, space, mappings:
    `${space.length} beginnotdefrange\n`
    + space.map(([first, last]) => `<${first}> <${last}> 0\n`).join("")
    + "endnotdefrange\n1 begincidrange\n"
    + `<${code(0x0300)}> <${code(0x036F)}> 768\nendcidrange\n` });
  const extracted = cmap({ name: name + "Unicode", type: 2, space, mappings: identity ? direct : ranges.map(([first, last]) =>
    `1 beginbfrange\n<${code(first)}> <${code(last)}> <${unicode(first)}>\nendbfrange\n`).join("") });
  const stream = data => `<< /Length ${data.length} >>\nstream\n${data}endstream`;
  const planeCode = value => high(value & 0xFFFF).padStart(4, "0");
  const planeMap = plane => nativeProjection?.maps.find(row => row.plane === plane)?.unicode ?? cmap({ name: name + "Plane" + plane, type: 2, space: [["0000", "FFFF"]],
    mappings: [...new Set(Array.from(text, scalar => scalar.codePointAt(0)))]
      .filter(value => value >>> 16 === plane)
      .map(value => `1 beginbfchar\n<${planeCode(value)}> <${unicode(value)}>\nendbfchar\n`).join("") });
  let active = 0;
  let planeContent = "<";
  for (const scalar of text) {
    const value = scalar.codePointAt(0);
    const plane = value >>> 16;
    if (plane !== active) {
      planeContent += `> Tj /F${plane + 1} 14 Tf <`;
      active = plane;
    }
    planeContent += planeCode(value);
  }
  planeContent += "> Tj";
  const content = planeSplit ? `BT /F1 14 Tf 3 Tr 20 100 Td ${planeContent} ET\n` : `BT /F1 14 Tf ${renderMode} Tr 20 100 Td <${Array.from(text, scalar => code(scalar.codePointAt(0))).join("")}> Tj ET\n`;
  const objects = [
    "<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Count 1 /Kids [3 0 R] >>",
    "<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 4 0 R /F2 11 0 R >> >> /MediaBox [0 0 500 200] /Contents 5 0 R >>",
    `<< /Type /Font /Subtype /Type0 /BaseFont /MapLabelSans /Encoding ${identity ? "/Identity-H" : "7 0 R"} /ToUnicode 8 0 R /DescendantFonts [6 0 R] >>`, stream(content),
    "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /MapLabelSans /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /DW 1000 /W [768 879 0] /CIDToGIDMap /Identity /FontDescriptor 9 0 R >>",
    stream(encoding), stream(planeSplit ? planeMap(0) : extracted),
    descriptor, `<< /Length ${font.length} /Length1 ${font.length} >>\nstream\n${font.toString("latin1")}\nendstream`,
    `<< /Type /Font /Subtype /Type0 /BaseFont /MapLabelSans /Encoding /Identity-H /ToUnicode 12 0 R /DescendantFonts [6 0 R] >>`, stream(planeMap(1)),
  ];
  let pdf = "%PDF-1.7\n";
  const xref = objects.map((item, index) => {
    const start = pdf.length;
    pdf += `${index + 1} 0 obj\n${item}\nendobj\n`;
    return String(start).padStart(10, "0") + " 00000 n \n";
  });
  const start = pdf.length;
  pdf += `xref\n0 ${objects.length + 1}\n0000000000 65535 f \n` + xref.join("")
    + `trailer\n<< /Size ${objects.length + 1} /Root 1 0 R >>\nstartxref\n${start}\n%%EOF\n`;
  return pdf;
};
const native = `ObjC.import("PDFKit");
function run(argv) { const pdf = $.PDFDocument.alloc.initWithURL($.NSURL.fileURLWithPath(argv[0])); return ObjC.unwrap(pdf.string); }`;
const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
mkdirSync(root, { recursive: true });
const staging = mkdtempSync(join(root, "pdf-unicode-"));
try {
  for (const [name, space, code, identity = false, renderMode = 3, planeSplit = false] of [
    ["Scalar", [["00000000", "0010FFFF"]], value => high(value).padStart(8, "0")],
    ["Utf16", [["0000", "D7FF"], ["E000", "FFFF"], ["D800DC00", "DBFFDFFF"]], unicode],
    ["Identity", [["0000", "FFFF"]], value => high([...new Set(Array.from(text, ch => ch.codePointAt(0)))].indexOf(value) + 32).padStart(4, "0"), true],
    ["PaintedIdentity", [["0000", "FFFF"]], value => high([...new Set(Array.from(text, ch => ch.codePointAt(0)))].indexOf(value) + 32).padStart(4, "0"), true, 0],
    ["PlaneSplit", [["0000", "FFFF"]], value => high(value & 0xFFFF).padStart(4, "0"), true, 3, true],
  ]) {
    const bytes = make(name, space, code, identity, renderMode, planeSplit);
    const file = join(staging, name + ".pdf");
    writeFileSync(file, Buffer.from(bytes, "latin1"));
    const reader = await getDocument({ data: new Uint8Array(Buffer.from(bytes, "latin1")), disableFontFace: true, useSystemFonts: false }).promise;
    try {
      const content = await (await reader.getPage(1)).getTextContent();
      const pdfjs = content.items.map(row => row.str ?? "").join("");
      const result = process.platform === "darwin" ?
        spawnSync("osascript", ["-l", "JavaScript", "-e", native, file], { encoding: "utf8" }) :
        { stdout: null };
      if (process.platform === "darwin") assert.equal(result.status, 0, result.stderr);
      if (name === "PlaneSplit" && nativeProjection) { assert.equal(pdfjs, text); if (process.platform === "darwin") assert.equal(result.stdout.trim(), text); }
      console.log(JSON.stringify({ encoding: name, expected: text, pdfjs, pdfkit: result.stdout?.trim() ?? null }));
    } finally { await reader.destroy(); }
  }
} finally { rmSync(staging, { recursive: true, force: true }); }
