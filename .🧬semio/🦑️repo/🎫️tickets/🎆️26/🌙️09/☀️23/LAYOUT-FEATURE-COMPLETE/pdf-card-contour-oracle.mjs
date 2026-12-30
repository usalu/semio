/** 🧵️ Compares production quadratic geometry through PDF.js against a Sharp SVG rendering. */
import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createCanvas,DOMMatrix,ImageData,Path2D } from "@napi-rs/canvas";
import sharp from "sharp";
Object.assign(globalThis,{DOMMatrix,ImageData,Path2D});
const {getDocument}=await import("pdfjs-dist/legacy/build/pdf.mjs");
const [fixture,output]=process.argv.slice(2);
const law=JSON.parse(await readFile(fixture,"utf8"));
const {width,height,move,line,control,end,tolerance}=law;
const read = name => readFile(join(output,name),"utf8");
const segments=await read("production-d.txt");
const independent=`M${move.join(" ")}L${line.join(" ")}ZM${move.join(" ")}Q${control.join(" ")} ${end.join(" ")}`;
const makeSvg=d=>Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><rect width="100%" height="100%" fill="white"/><path d="${d}" fill="none" stroke="black" stroke-width="4"/></svg>`);
const reference=await sharp(makeSvg(independent)).ensureAlpha().raw().toBuffer();
const svg=await sharp(makeSvg(segments)).ensureAlpha().raw().toBuffer();
const ops=await read("production-ops.txt");
const content=`1 1 1 rg 0 0 ${width} ${height} re f\nq\n1 0 0 -1 0 ${height} cm\n0 0 0 RG 4 w\n${ops}S\nQ\n`;
const pdf=makePdf(content);
await writeFile(join(output,"production-contour.pdf"),pdf);
const doc=await getDocument({data:new Uint8Array(pdf),disableFontFace:true}).promise;
const page=await doc.getPage(1);
const canvas=createCanvas(width,height);
const context=canvas.getContext("2d");
await page.render({canvasContext:context,viewport:page.getViewport({scale:1})}).promise;
const pixels=context.getImageData(0,0,width,height).data;
assert.deepEqual(svg,reference);
const actual=ops.trim().split("\n").at(-1).split(" ").slice(0,6).map(Number);
const toward=point=>point.map((coordinate,axis)=>coordinate+(control[axis]-coordinate)*2/3);
assert.deepEqual(actual,[...toward(move),...toward(end),...end]);
const level=([x,y],bytes)=>bytes[(y*width+x)*4];
for (const point of [law.curveOn,law.curveOff]) assert.ok(Math.abs(level(point,pixels)-level(point,reference))<=tolerance,`paint differs at ${point}: PDF ${level(point,pixels)}, SVG ${level(point,reference)}`);
console.log("Production PDF cubic controls match the authored quadratic after Close. Independent SVG and PDF.js agree at both curve probes.");
function makePdf(content){
    const objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${width} ${height}] /Contents 4 0 R >>`,
        `<< /Length ${content.length} >>\nstream\n${content}endstream`
    ];
    let body="%PDF-1.4\n";
    const offsets=[0];
    for (const [at,object] of objects.entries()) {
        offsets.push(body.length);
        body+=`${at+1} 0 obj\n${object}\nendobj\n`;
    }
    const start=body.length;
    return Buffer.from(body+`xref\n0 ${offsets.length}\n0000000000 65535 f \n`+offsets.slice(1).map(offset=>`${String(offset).padStart(10,"0")} 00000 n \n`).join("")+`trailer\n<< /Size ${offsets.length} /Root 1 0 R >>\nstartxref\n${start}\n%%EOF\n`);
}
