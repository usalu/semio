/** 🗂️ Reads the four exports of the Demo: the SVG with saxes, the PDF with pdf.js, the PNG with pngjs and the DXF by its group codes. */
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";
import { PNG } from "pngjs";
import { SaxesParser } from "saxes";
import fixture from "../../../../../../🧩️composition/🧪️tests/🖼️generation2d-mounted-svg/🔣️.json" with { type: "json" };

function checkSvg(content: Uint8Array): void {
  const parser = new SaxesParser({ xmlns: true });
  const paths: string[] = [];
  parser.on("opentag", tag => {
    if (tag.local === "path") paths.push((tag.attributes.d?.value.match(/[A-Za-z]|[-+]?(?:\d+(?:\.\d*)?|\.\d+)/g) ?? []).join(" "));
  });
  parser.write(new TextDecoder("utf-8", { fatal: true }).decode(content)).close();
  const width = fixture.steps.find(step => step.action === "initial")!.width;
  const expected = `M 0 0 L ${width} 0 L ${width} ${fixture.height} L 0 ${fixture.height} Z`;
  if (paths.length !== 1 || paths[0] !== expected) throw Error(`The SVG does not hold the Demo rectangle (${paths.join(" | ")})`);
}

async function checkPdf(content: Uint8Array): Promise<void> {
  const task = getDocument({ data: new Uint8Array(content) });
  try {
    const operators = await (await (await task.promise).getPage(1)).getOperatorList();
    if (!operators.fnArray.includes(OPS.constructPath)) throw Error("The PDF page paints no path");
  } finally {
    await task.destroy();
  }
}

function checkPng(content: Uint8Array): void {
  const { data } = PNG.sync.read(Buffer.from(content));
  for (let offset = 0; offset < data.length; offset += 4) if (data[offset + 3]! > 200 && data[offset]! < 80 && data[offset + 1]! < 80 && data[offset + 2]! < 80) return;
  throw Error("The PNG holds no dark outline");
}

function checkDxf(content: Uint8Array): void {
  const lines = new TextDecoder("utf-8", { fatal: true }).decode(content).trimEnd().split(/\r?\n/u).map(line => line.trim());
  const entities = lines.filter((_, index) => index % 2 === 1 && lines[index - 1] === "0");
  if (lines.length % 2 !== 0 || entities.at(-1) !== "EOF" || !entities.includes("POLYLINE")) throw Error(`The DXF holds no outline (entities ${entities.join(" ")})`);
}

async function verifyDownload({ filename, content }: { filename: string; content: Uint8Array }, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  if (filename === "drawing.svg") checkSvg(content);
  else if (filename === "drawing.pdf") await checkPdf(content);
  else if (filename === "drawing.png") checkPng(content);
  else if (filename === "drawing.dxf") checkDxf(content);
  else throw Error(`Unexpected file ${filename}`);
}

/** 🧰️ The download verifier of the export journey. */
export function exportVerifiersV1() {
  return { verifyDownload };
}
