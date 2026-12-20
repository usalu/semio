import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { SaxesParser } from "saxes";
import law from "./🔣️.json";
import schema from "./🔣️.schema.json";
import { verifyEditedDemoSvgV1 } from "../../../🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/📤️export/📐️svg.ts";
const svg = (width: number, height: number, margin: number) => new TextEncoder().encode(`<svg xmlns="http://www.w3.org/2000/svg" width="${width + 2 * margin}" height="${height + 2 * margin}"><path d="M 0 0 L ${width} 0 L ${width} ${height} L 0 ${height} Z"/></svg>`);
const edited = law.steps.find(step => step.action === "apply")!;
test("the export law is dispatched as exportDocument with format svg", () => { expect(new Ajv2020().compile(schema)(law)).toBe(true); expect(law.command).toEqual({ id: "exportDocument", args: { format: "svg" }, chord: "mod+shift+e" }); });
test("committed history has the independent canvas dimensions", () => { expect(law.steps.map(step => step.width + 2 * law.margin)).toEqual([62, 63, 62, 63]); expect(law.height + 2 * law.margin).toBe(42); });
test("the download is the drawing.svg image/svg+xml media export", () => {
  expect(law.download).toEqual({ effect: "DownloadMediaExport", filename: "drawing.svg", mimeType: "image/svg+xml" });
  const signal = new AbortController().signal;
  expect(() => verifyEditedDemoSvgV1({ filename: law.download.filename, content: svg(edited.width, law.height, law.margin) }, signal)).not.toThrow();
  expect(() => verifyEditedDemoSvgV1({ filename: "drawing.png", content: svg(edited.width, law.height, law.margin) }, signal)).toThrow();
  expect(() => verifyEditedDemoSvgV1({ filename: law.download.filename, content: svg(30, law.height, law.margin) }, signal)).toThrow();
});

test("the initial demo rectangle has the shared viewer dimensions", () => {
  const width = law.steps.find(step => step.action === "initial")!.width;
  const parser = new SaxesParser({ xmlns: true });
  let path = "";
  parser.on("opentag", tag => { if (tag.local === "path") path = tag.attributes.d?.value ?? ""; });
  parser.write(new TextDecoder().decode(svg(width, law.height, law.margin))).close();
  expect(path.match(/[A-Za-z]|[-+]?(?:\d+(?:\.\d*)?|\.\d+)/g)).toEqual(["M", "0", "0", "L", String(width), "0", "L", String(width), String(law.height), "L", "0", String(law.height), "Z"]);
});
