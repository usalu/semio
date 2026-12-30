import { readFileSync } from "node:fs";
const pdfjs = await import("/Users/ueli/Documents/semio/node_modules/pdfjs-dist/legacy/build/pdf.mjs");
for (const path of process.argv.slice(2)) {
  const document = await pdfjs.getDocument({ data: new Uint8Array(readFileSync(path)), verbosity: 0 }).promise;
  const list = await (await document.getPage(1)).getOperatorList();
  console.log(path.split("/").pop(), "pages", document.numPages, "painted images", list.fnArray.filter((fn) => fn === pdfjs.OPS.paintImageXObject || fn === pdfjs.OPS.paintInlineImageXObject).length);
}
