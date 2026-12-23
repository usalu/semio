/** 🌈️ Checks the files and the reported loss of the Demo drawing with a linear gradient, the SVG with saxes, the PDF with pdf.js and the PNG with pngjs. */
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";
import { PNG } from "pngjs";
import { SaxesParser } from "saxes";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";
import { probeFlowGraphV1 } from "../🔬️canvas/🟦️.ts";

const LOSS = ["a gradient is written as its average colour", "ein Farbverlauf wird als seine mittlere Farbe geschrieben"];

function checkSvg(content: Uint8Array): void {
  const parser = new SaxesParser({ xmlns: true });
  const fills: string[] = [];
  const gradients: string[] = [];
  let stops = 0;
  parser.on("opentag", tag => {
    if (tag.local === "linearGradient") gradients.push(tag.attributes.id?.value ?? "");
    if (tag.local === "stop") stops++;
    if (tag.local === "path") fills.push(tag.attributes.fill?.value ?? "");
  });
  parser.write(new TextDecoder("utf-8", { fatal: true }).decode(content)).close();
  if (gradients.length !== 1 || stops < 2 || !fills.includes(`url(#${gradients[0]})`)) throw Error(`No path is filled by the linear gradient (gradients ${gradients.length}, stops ${stops}, fills ${fills.join(" ")})`);
}

async function checkPdf(content: Uint8Array): Promise<void> {
  const task = getDocument({ data: new Uint8Array(content) });
  try {
    const operators = await (await (await task.promise).getPage(1)).getOperatorList();
    if (!operators.fnArray.includes(OPS.shadingFill)) throw Error("The PDF page paints no shading");
  } finally {
    await task.destroy();
  }
}

function checkPng(content: Uint8Array): void {
  const { data } = PNG.sync.read(Buffer.from(content));
  let red = false;
  let blue = false;
  for (let offset = 0; offset < data.length; offset += 4) {
    if (data[offset + 3]! < 200 || data[offset + 1]! > 60) continue;
    red ||= data[offset]! > 180 && data[offset + 2]! < 90;
    blue ||= data[offset + 2]! > 180 && data[offset]! < 90;
  }
  if (!red || !blue) throw Error(`The PNG does not run from red to blue (red ${red}, blue ${blue})`);
}

function checkDxf(content: Uint8Array): void {
  const lines = new TextDecoder("utf-8", { fatal: true }).decode(content).trimEnd().split(/\r?\n/u).map(line => line.trim());
  const entities = lines.filter((_, index) => index % 2 === 1 && lines[index - 1] === "0");
  if (lines.length % 2 !== 0 || entities.at(-1) !== "EOF" || !entities.includes("SOLID") || !entities.includes("POLYLINE")) throw Error(`The DXF holds no filled, outlined rectangle (entities ${entities.join(" ")})`);
}

/** 📥️ Checks one downloaded file of the gradient drawing by its name. */
export async function verifyGradientDownloadV1({ filename, content }: { filename: string; content: Uint8Array }, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  if (filename === "drawing.svg") checkSvg(content);
  else if (filename === "drawing.pdf") await checkPdf(content);
  else if (filename === "drawing.png") checkPng(content);
  else if (filename === "drawing.dxf") checkDxf(content);
  else throw Error(`Unexpected file ${filename}`);
}

/** 🕸️ Requires the gradient node between the rectangle and the outline. */
export async function requireGradientWiredV1(page: MatrixPageV1): Promise<void> {
  const wires = (await probeFlowGraphV1(page))?.synapses.map(wire => `${wire.from}>${wire.to}.${wire.toPort}`) ?? [];
  const into = wires.find(wire => /^rect>draw_gradient_linear_\w+\.drawing$/u.test(wire));
  const gradient = into?.slice("rect>".length, -".drawing".length);
  if (!gradient || !wires.includes(`${gradient}>outline.drawing`) || wires.includes("rect>outline.drawing")) throw Error(`The gradient is not wired into the drawing: ${wires.join(" ")}`);
}

/** 📣️ Requires the DXF loss notice on screen in both languages. */
export async function requireGradientLossV1(page: MatrixPageV1): Promise<void> {
  const shown = await page.probe<boolean>(`${JSON.stringify(LOSS)}.every(sentence => document.body.textContent.includes(sentence))`);
  if (!shown) throw Error("The DXF export does not report the flattened gradient");
}
