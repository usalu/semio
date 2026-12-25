/** 🎭️ An SVG clip path rendered by librsvg agrees with the probes the native mask coverage is checked against. */
import {test,expect} from "bun:test";
import sharp from "sharp";
import fixture from "./🔣️.json";

test("mask coverage probes match an SVG clip path",async()=>{
 const path=(layer:(typeof fixture.layers)[number])=>layer.segments.map(segment=>segment.kind==="close"?"Z":(segment.kind==="move"?"M":"L")+segment.to!.join(" ")).join("");
 const shapes=fixture.layers.filter(layer=>layer.matte).map(layer=>`<path d="${path(layer)}" transform="matrix(${(layer.transform??[1,0,0,1,0,0]).join(" ")})"/>`).join("");
 const content=fixture.layers.filter(layer=>!layer.matte).map(layer=>`<path d="${path(layer)}" fill="red" clip-path="url(#m)"/>`).join("");
 const pixels=await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${fixture.width}" height="${fixture.height}"><clipPath id="m">${shapes}</clipPath>${content}</svg>`)).ensureAlpha().raw().toBuffer();
 for(const probe of fixture.probes)expect(pixels[(probe.at[1]!*fixture.width+probe.at[0]!)*4+3]!>127,probe.at.join()).toBe(probe.covered);
});
