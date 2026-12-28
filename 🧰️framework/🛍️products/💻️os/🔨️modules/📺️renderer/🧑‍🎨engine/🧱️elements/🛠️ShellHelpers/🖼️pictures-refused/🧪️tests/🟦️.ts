/** 🖼️ Law: no picture, and no file holding one, passes. */
import { expect, test } from "bun:test";
import { carriesPictureV1, withoutPicturesV1 } from "../🟦️.ts";

const cases: readonly (readonly [string, string, string, boolean])[] = [
  ["a.png", "image/png", "x", true],
  ["a.JPG", "", "x", true],
  ["a.svg", "image/svg+xml", '<svg><rect/></svg>', false],
  ["a.svg", "image/svg+xml", '<svg><image href="data:image/png;base64,AA"/></svg>', true],
  ["a.svg", "image/svg+xml", '<svg:svg><svg:image href="b.png"/></svg:svg>', true],
  ["a.json", "application/json", '{"layers":[{"kind":"image","imageKey":"k"}]}', true],
  ["a.json", "application/json", '{"layers":[{"kind":"text","content":"image"}]}', false],
  ["a.pdf", "application/pdf", "<< /Type /XObject /Subtype /Image >>", true],
  ["a.dxf", "", "0\nSECTION", false],
  ["a.dxf", "image/vnd.dxf", "0\nSECTION", false],
  ["a.DXF", "image/x-dxf", "0\nSECTION", false],
  ["a.dxf", "application/dxf", "0\nSECTION", false],
  ["a.dwg", "", "0\nSECTION", false],
  ["a.dwg", "image/vnd.dwg", "0\nSECTION", false],
  ["a.DWG", "image/x-dwg", "0\nSECTION", false],
  ["a.dwg", "application/acad", "0\nSECTION", false],
  ["a", "image/png", "x", true],
  ["a", "image/jpeg", "x", true],
  ["a", "image/gif", "x", true],
  ["a", "image/webp", "x", true],
  ["a", "image/svg+xml", "<svg><rect/></svg>", false],
];

test("pictures and files holding one are left out and named", async () => {
  const files = cases.map(([name, type, text]) => new File([text], name, { type }));
  const refused: File[] = [];
  const kept = await withoutPicturesV1(files, (file) => refused.push(file));
  expect(files.map((file) => refused.includes(file))).toEqual(cases.map((entry) => entry[3]));
  expect(kept.length + refused.length).toBe(files.length);
  expect(carriesPictureV1('<svg viewBox="0 0 1 1"><path d="M0 0"/></svg>')).toBe(false);
});
