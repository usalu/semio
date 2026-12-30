/** 🧭️ Independently checks EXIF transport and exact upright samples for Layout print. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import sharp from "sharp";
import { crc32 } from "node:zlib";
import { blake3 } from "@noble/hashes/blake3.js";
import { createRequire } from "node:module";
import { getDocument } from "pdfjs-dist/legacy/build/pdf.mjs";

const [folder, mode = "--prepare"] = process.argv.slice(2);
await mkdir(folder, {recursive: true});
const width = 80, height = 48;
const colors = [[189,33,56],[39,159,66],[27,83,205],[222,165,32]];
const pixels = Buffer.alloc(width * height * 3);
for (let y=0;y<height;y++) {
    for (let x=0;x<width;x++) pixels.set(colors[(y>=height/2?2:0)+(x>=width/2?1:0)], (y*width+x)*3);
}
const input = () => sharp(pixels, {raw: {width,height,channels:3}});
const original = await input().jpeg({quality:100,chromaSubsampling:"4:4:4"}).toBuffer();
const marker = (id, payload) => Buffer.concat([Buffer.from([255,id,(payload.length+2)>>8,(payload.length+2)&255]),payload]);
function exif(orientation, offset, little = true) {
    const body = Buffer.alloc(offset+18);
    body.write(little ? "II" : "MM");
    const short = little ? body.writeUInt16LE.bind(body) : body.writeUInt16BE.bind(body);
    const long = little ? body.writeUInt32LE.bind(body) : body.writeUInt32BE.bind(body);
    short(42,2);long(offset,4);short(1,offset);
    short(0x0112,offset+2);short(3,offset+4);long(1,offset+6);short(orientation,offset+10);
    return Buffer.concat([Buffer.from([69,120,105,102,0,0]),body]);
}
const rows = [];
for (const orientation of [1,2,3,4,5,6,7,8,6]) {
    const split = rows.length === 8;
    const prefix = split ? [marker(225,Buffer.from("other-app1")),marker(254,Buffer.alloc(8172,65))] : [];
    const source = Buffer.concat([original.subarray(0,2),...prefix,marker(225,exif(orientation,split?10011:8,orientation%2===0)),original.subarray(2)]);
    const name = split ? "orientation-6-span" : "orientation-"+orientation;
    const {data,info} = await sharp(source).autoOrient().ensureAlpha().raw().toBuffer({resolveWithObject:true});
    const expected = orientation >= 5 ? [height,width] : [width,height];
    assert.deepEqual([info.width,info.height],expected,name);
    if (mode === "--prepare") {
        await writeFile(join(folder,name+".jpg"),source);
        await writeFile(join(folder,name+".rgba"),data);
        await writeFile(join(folder,name+".address.txt"),"blake3:"+Buffer.from(blake3(source)).toString("hex"));
    } else if (mode === "--check") {
        const actual = await readFile(join(folder,name+".upright.rgba"));
        assert.equal(actual.length,data.length,name);
        assert.ok(actual.every((byte,i)=>Math.abs(byte-data[i])<=3),name);
    }
    rows.push([name,orientation,...expected].join(String.fromCharCode(9)));
}
if (mode === "--prepare") {
    await writeFile(join(folder,"cases.tsv"),rows.join(String.fromCharCode(10))+String.fromCharCode(10));
    const actualPng = await input().withMetadata({orientation:6}).png().toBuffer();
    const bare = await input().png().toBuffer();
    const tiff = exif(6,250,false).subarray(6);
    const exifChunk = Buffer.alloc(tiff.length + 12);
    exifChunk.writeUInt32BE(tiff.length);
    exifChunk.write("eXIf",4);
    tiff.copy(exifChunk,8);
    exifChunk.writeUInt32BE(crc32(exifChunk.subarray(4,-4)),exifChunk.length-4);
    const before = Buffer.concat([bare.subarray(0,33),exifChunk,bare.subarray(33)]);
    const after = Buffer.concat([bare.subarray(0,-12),exifChunk,bare.subarray(-12)]);
    const corrupt = Buffer.from(after);
    corrupt[corrupt.length-13] ^= 1;
    for (const [label,bytes] of [["png-plain",bare],["png-exif-before",before],["png-exif-after",after],["png-exif-bad-crc",corrupt]]) {
        await writeFile(join(folder,label+".png"),bytes);
        await writeFile(join(folder,label+".address.txt"),"blake3:"+Buffer.from(blake3(bytes)).toString("hex"));
    }
    await writeFile(join(folder,"orientation-6.png"),actualPng);
    await writeFile(join(folder,"orientation-6-png.address.txt"),"blake3:"+Buffer.from(blake3(actualPng)).toString("hex"));
    for (const [name,bytes] of [["jpeg",await readFile(join(folder,"orientation-6.jpg"))],["png",actualPng]]) {
        const stored = await sharp(bytes).ensureAlpha().raw().toBuffer({resolveWithObject:true});
        assert.deepEqual([stored.info.width,stored.info.height],[80,48]);
        await writeFile(join(folder,"card-"+name+".stored.rgba"),stored.data);
    }
}
console.log("Sharp agreed with",rows.length,"upright JPEG reference frames",mode);

if (mode === "--card" || mode === "--mounted") {
    const createCanvas = createRequire(import.meta.resolve("pdfjs-dist/legacy/build/pdf.mjs"))("@napi-rs/canvas").createCanvas;
    for (const key of ["direct-jpeg","direct-png-before","direct-png-after","card-jpeg","card-png"]) {
        const isCard = key.startsWith("card");
        const directPng = key.startsWith("direct-png");
        const filename = directPng ? `png-exif-${key.split("-").at(-1)}.png` : key.endsWith("png") ? "orientation-6.png"
            : isCard ? "orientation-6.jpg" : "orientation-6-span.jpg";
        const source = await readFile(join(folder,filename));
        const image = directPng ? sharp(source).rotate(90) : sharp(source).autoOrient();
        const upright = await image.ensureAlpha().raw().toBuffer({resolveWithObject:true});
        assert.deepEqual([upright.info.width,upright.info.height],[48,80],filename);
        if (mode === "--card") {
            if (!isCard) continue;
            const crop = await sharp(upright.data,{raw:{width:48,height:80,channels:4}})
                .extract({left:12,top:0,width:36,height:60}).raw().toBuffer();
            assert.deepEqual(await readFile(join(folder,key+".crop.rgba")),crop,key);
            continue;
        }
        const direct = (u,v) => [20+u,10+v];
        const rotated = (u,v) => [58-v,32+u];
        const probePoints = isCard ? [[5,8],[29,8],[5,54],[29,54]] : [[7,10],[39,10],[7,62],[39,62]];
        const sampleSource = (u,v) => {
            const index = (v*48+u+(isCard?12:0))*4;
            return upright.data.subarray(index,index+4);
        };
        const position = isCard ? rotated : direct;
        const assertColor = (actual,expected,name) => assert.ok(
            [...actual].every((actual,i)=>Math.abs(actual-expected[i])<=5), name+" "+actual+" vs "+expected);
        const png = await sharp(join(folder,"mounted-"+key+".png")).ensureAlpha().raw().toBuffer({resolveWithObject:true});
        assert.deepEqual([png.info.width,png.info.height],[100,100]);
        for (const [u,v] of probePoints) {
            const [x,y] = position(u,v);
            const index = (y*100+x)*4;
            assertColor(png.data.subarray(index,index+4), sampleSource(u,v), key+" PNG");
        }
        const bytes = await readFile(join(folder,"mounted-"+key+".pdf"));
        const raw = bytes.toString("latin1");
        assert.ok(/\/TrimBox\s*\[5 5 105 105\]/u.test(raw),key);
        assert.ok(/\/BleedBox\s*\[0 0 110 110\]/u.test(raw),key);
        const loading = getDocument({data:new Uint8Array(bytes),stopAtErrors:true});
        try {
            const doc = await loading.promise;
            const page = await doc.getPage(1);
            const viewport = page.getViewport({scale:1});
            assert.deepEqual([viewport.width,viewport.height],[110,110]);
            const canvas = createCanvas(110,110), ctx=canvas.getContext("2d");
            await page.render({canvasContext:ctx,viewport,background:"rgb(255,255,255)"}).promise;
            const pdfPoints = isCard ? [...probePoints,[5,59]] : probePoints;
            for (const [u,v] of pdfPoints) {
                const [x,y] = position(u,v);
                assertColor(ctx.getImageData(x+5,y+5,1,1).data,sampleSource(u,v),key+" PDF");
            }
            if (isCard) assert.deepEqual([...ctx.getImageData(1,42,1,1).data],[255,255,255,255],key);
        } finally { await loading.destroy(); }
    }
    console.log("Exact cropped card paint and print geometry verified",mode);
}

if (mode === "--png-direct") {
    const bare = await readFile(join(folder,"png-plain.png"));
    const upright = await sharp(bare).rotate(90).ensureAlpha().raw().toBuffer({resolveWithObject:true});
    assert.deepEqual([upright.info.width,upright.info.height],[48,80]);
    for (const when of ["before","after"]) {
        const actual = await readFile(join(folder,`png-exif-${when}.upright.rgba`));
        assert.deepEqual(actual,upright.data);
    }
    console.log("Sharp rotation agrees with both PNG eXIf placements");
}
