import assert from "node:assert/strict";
import { SaxesParser } from "saxes";

const fixture = await Bun.file(process.argv[2]).json();
const spreadsheet = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";

function parse(xml) {
  const tree = { children: [] }, stack = [tree];
  const parser = new SaxesParser({ xmlns: true });
  parser.on("opentag", tag => {
    const node = { local: tag.local, uri: tag.uri, children: [] };
    stack.at(-1).children.push(node);
    stack.push(node);
  });
  parser.on("closetag", () => stack.pop());
  const append = value => stack.at(-1).children.push(value);
  parser.on("text", append);
  parser.on("cdata", append);
  parser.write(`<root xmlns="${spreadsheet}">${xml}</root>`).close();
  return tree.children[0];
}

const nodes = (node, local) => node?.children.filter(child => child.local === local && child.uri === spreadsheet) ?? [];
const text = node => node?.children.filter(child => typeof child === "string").join("") ?? "";
const decode = value => value.replace(/_x([0-9a-f]{4})_/giu, (_, hex) => String.fromCharCode(Number.parseInt(hex, 16)));
const rich = node => node?.children.flatMap(child => child.uri !== spreadsheet ? [] : child.local === "t" ? [child] : child.local === "r" ? nodes(child, "t") : []).map(node => decode(text(node))).join("") ?? "";

const strings = fixture.sharedStrings.map(xml => rich(nodes(parse(xml), "si")[0]));
for (const row of fixture.worksheet) {
  const cell = parse(row.body);
  const value = text(nodes(cell, "v")[0]);
  const observed = row.type === "inlineStr" ? rich(nodes(cell, "is")[0]) : row.type === "s" ? strings[Number(value)] : row.type === "str" ? decode(value) : value;
  assert.equal(observed, row.text, row.address);
}
console.log(`Saxes verified ${fixture.worksheet.length} worksheet text cases`);
