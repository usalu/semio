import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { offsetGeometryV1 } from "./offset-geometry-dec30.mjs";
import { svgVectorOracleV1 } from "./svg-vector-export-dec30.mjs";
const input = JSON.parse(await readFile(new URL("./offset-geometry-dec30.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("./offset-geometry-dec30.schema.json", import.meta.url), "utf8"));
const original = {bounds:{left:40,top:40,width:120,height:120}, coloredPixels:14400};
const expanded = {bounds:{left:25,top:25,width:150,height:150}, coloredPixels:22500};
test("offset oracle accepts correct preview, cancel, apply and undo geometry", () => {
 assert(new Ajv().validate(schema,input));
 assert.doesNotThrow(() => offsetGeometryV1({original,preview:original,cancelled:original,applied:expanded,undone:original},input));
});
test("offset oracle rejects premature document edits and a visually wrong offset", () => {
 assert.throws(() => offsetGeometryV1({original,preview:expanded,cancelled:original,applied:expanded,undone:original},input));
 assert.throws(() => offsetGeometryV1({original,preview:original,cancelled:original,applied:original,undone:original},input));
 assert.throws(() => offsetGeometryV1({original,preview:original,cancelled:original,applied:{...expanded,bounds:{...expanded.bounds,width:145}},undone:original},input));
 assert.throws(() => offsetGeometryV1({original,preview:original,cancelled:original,applied:expanded,undone:expanded},input));
});

test("rasterized SVG square agrees with analytical 15-unit miter offset", async () => {
 const fixture=JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.json",import.meta.url),"utf8"));
 const spec=JSON.parse(await readFile(new URL("./svg-vector-export-dec30.json",import.meta.url),"utf8"));
 const expanded=fixture.svg.replace('x="40" y="40" width="120" height="120"','x="25" y="25" width="150" height="150"');
 const source=await svgVectorOracleV1(Buffer.from(fixture.svg),spec), result=await svgVectorOracleV1(Buffer.from(expanded),spec);
 assert.doesNotThrow(()=>offsetGeometryV1({original:source,preview:source,cancelled:source,applied:result,undone:source},input));
});
