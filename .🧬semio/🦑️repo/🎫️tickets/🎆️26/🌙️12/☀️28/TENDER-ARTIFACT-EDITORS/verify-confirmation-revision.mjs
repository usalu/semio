import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
const {decode}=await import(resolve("exchange.ts"));
const {gaebOrders}=await import(resolve("formats/xml.ts"));
const {enclosedOrders}=await import(resolve("order-source.ts"));
const {produceOrderPages}=await import(resolve("order-publication.ts"));
const source=new Uint8Array(await readFile(new URL("./🗑️generated/edited.x87",import.meta.url)));
const [doc]=await decode(source,"edited.x87");
const metadata=gaebOrders.get(doc);
assert.ok(metadata?.editable && metadata.order?.confirmation);
const fixture=JSON.parse(await readFile(resolve("../../../🌎️hub/🧩️compositions/📑️tender/🧪️tests/gaeb-native.json")));
assert.equal(doc.items.find(row=>row.kind==="item").price,fixture.editedPrice);
for (const de of [true,false]) for(const format of ["layout","pdf"]){
  const {output}=await produceOrderPages(doc,source,format,de);
  const [restored]=await decode(output,format==="pdf"?"order.pdf":"order.layout.json");
  assert.deepEqual(restored,doc);
  assert.deepEqual(gaebOrders.get(restored)?.order,metadata.order);
  const original=enclosedOrders.get(restored);
  assert.match(original.name,/\.x87$/);
  assert.deepEqual(new Uint8Array(await original.arrayBuffer()),source);
  console.log("Native revision through browser publication",de,format);
}
