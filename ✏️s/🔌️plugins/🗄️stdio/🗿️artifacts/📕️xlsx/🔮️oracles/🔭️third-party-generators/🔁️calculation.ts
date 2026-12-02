/** 🔁️ Verifies neutral calculation-property vectors with jszip and fast-xml-parser. */
import { deepStrictEqual } from "node:assert";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import JSZip from "jszip";
import { XMLBuilder, XMLParser } from "fast-xml-parser";

const path = join(import.meta.dir, "../../🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔁️calculation-properties/🔣️.json");
const fixture = JSON.parse(readFileSync(path, "utf8"));
const parser = new XMLParser({ignoreAttributes: false, attributeNamePrefix: "@_", preserveOrder: true, trimValues: false});
const builder = new XMLBuilder({ignoreAttributes: false, attributeNamePrefix: "@_", preserveOrder: true, suppressEmptyNode: true});
const name = (node: Record<string, unknown>) => Object.keys(node).find(key => key !== ":@")!;
for (const row of fixture.cases) {
  const zip = new JSZip();
  zip.file("xl/workbook.xml", row.before);
  const input = await JSZip.loadAsync(await zip.generateAsync({type: "uint8array"}));
  const root = parser.parse(await input.file("xl/workbook.xml")!.async("string"))[0];
  const rootName = name(root);
  const nodes = root[rootName] as Record<string, unknown>[];
  const prefix = rootName.includes(":") ? rootName.split(":")[0] + ":" : "";
  const target = row.mutation.params.node;
  if (target && target.name !== `${prefix}calcPr`) {
    if (row.after !== undefined) throw new Error(`${row.id}: expected a rejected node`);
    continue;
  }
  const index = nodes.findIndex(node => name(node) === `${prefix}calcPr`);
  const replacement = target && { [target.name]: [], ":@": Object.fromEntries(target.attrs.map((attr: {name: string; value: string}) => [`@_${attr.name}`, attr.value])) };
  if (index >= 0) nodes.splice(index, 1, ...(replacement ? [replacement] : []));
  else if (replacement) {
    const extension = nodes.findIndex(node => name(node) === `${prefix}extLst`);
    nodes.splice(row.mutation.params.index ?? (extension < 0 ? nodes.length : extension), 0, replacement);
  }
  input.file("xl/workbook.xml", builder.build([root]));
  const output = await JSZip.loadAsync(await input.generateAsync({type: "uint8array"}));
  deepStrictEqual(parser.parse(await output.file("xl/workbook.xml")!.async("string")), parser.parse(row.after), row.id);
  console.log(`[xlsx calculation] ${row.id} passed`);
}
