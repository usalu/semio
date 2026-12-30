import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {test} from "node:test";
import Ajv from "ajv";
import {svgVectorOracleV1} from "./svg-vector-export-dec30.mjs";
const spec=JSON.parse(await readFile(new URL("./svg-vector-export-dec30.json",import.meta.url),"utf8"));
const schema=JSON.parse(await readFile(new URL("./svg-vector-export-dec30.schema.json",import.meta.url),"utf8"));
const fixture=JSON.parse(await readFile(new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.json",import.meta.url),"utf8"));
test("requires a visible filled vector square in the synthetic drawing color",async()=>{
 assert.equal(new Ajv().validate(schema,spec),true);
 const result=await svgVectorOracleV1(Buffer.from(fixture.svg),spec);assert(result.vectors>0&&result.coloredPixels>=spec.minimumPixels);
 await assert.rejects(svgVectorOracleV1(Buffer.from(fixture.svg.replace("#1f77e0","#ff0000")),spec),/colored pixels/i);
 await assert.rejects(svgVectorOracleV1(Buffer.from(fixture.svg.replace('<rect x="40" y="40" width="120" height="120" fill="#1f77e0"/>','<circle cx="100" cy="100" r="60" fill="#1f77e0"/>')),spec),/filled square/i);
 await assert.rejects(svgVectorOracleV1(Buffer.from(fixture.svg.replace('</svg>','<image href="data:image/png;base64,AA=="/></svg>')),spec),/raster or active/i);
 await assert.rejects(svgVectorOracleV1(Buffer.from('<svg xmlns="http://www.w3.org/2000/svg">'),spec));
});

test("rejects square clipped by the viewport while accepting transformed geometry",async()=>{
 const clipped=fixture.svg.replace("0 0 200 200","80 80 40 40");
 await assert.rejects(svgVectorOracleV1(Buffer.from(clipped),spec),/clipped/i);
 const transformed=fixture.svg.replace("<rect x=\"40\" y=\"40\" width=\"120\" height=\"120\"","<rect transform=\"translate(40 40) scale(2)\" x=\"0\" y=\"0\" width=\"60\" height=\"60\"");
 assert((await svgVectorOracleV1(Buffer.from(transformed),spec)).coloredPixels>=spec.minimumPixels);
});
