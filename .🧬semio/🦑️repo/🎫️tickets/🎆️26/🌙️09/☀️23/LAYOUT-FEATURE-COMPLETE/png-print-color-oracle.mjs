/** 🎨️ Checks that the streamed sRGB declaration leaves the composed samples and print density intact. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { crc32 } from "node:zlib";
import sharp from "sharp";

const [fixture, output, mode = "--check"] = process.argv.slice(2);
const law = JSON.parse(await readFile(fixture,"utf8"));
const samples = Buffer.from(law.samples);
const {width,height,pixelsPerMetre,gamma,renderingIntent,boundedCase} = law;
let noiseState = boundedCase.seed;
const noise = Buffer.from(Array.from({length:boundedCase.width*boundedCase.height*4},() => {
    noiseState ^= noiseState << 13;
    noiseState ^= noiseState >>> 17;
    noiseState ^= noiseState << 5;
    return noiseState & 255;
}));
if (mode === "--prepare") {
    await mkdir(output,{recursive:true});
    await writeFile(join(output,"samples.rgba"),samples);
    await writeFile(join(output,"extent.txt"),`${width} ${height}`);
    await writeFile(join(output,"noise.rgba"),noise);
    await writeFile(join(output,"noise-extent.txt"),`${boundedCase.width} ${boundedCase.height}`);
    const reference=await sharp(samples,{raw:{width,height,channels:4}}).withIccProfile("srgb").png().toBuffer();
    await writeFile(join(output,"sharp-srgb.png"),reference);
} else {
    const read=n=>readFile(join(output,n));
    const [tagged,plain,reference]=await Promise.all([read("layout-srgb.png"),read("plain.png"),read("sharp-srgb.png")]);
    const chunks=readChunks(tagged), control=readChunks(plain);
    assert.deepEqual(chunks.map(x=>x[0]),["IHDR","gAMA","sRGB","pHYs","IDAT","IEND"]);
    assert.deepEqual(control.map(x=>x[0]),["IHDR","pHYs","IDAT","IEND"]);
    assert.deepEqual(chunks[1][1].readUInt32BE(),gamma);
    assert.deepEqual([...chunks[2][1]],[renderingIntent]);
    for (const [kind,payload] of control) assert.deepEqual(chunks.find(x=>x[0]===kind)?.[1],payload,kind);
    const density=chunks[3][1];
    assert.deepEqual([density.readUInt32BE(0),density.readUInt32BE(4),density[8]],[pixelsPerMetre,pixelsPerMetre,1]);
    for (const bytes of [tagged,plain,reference]) {
        const {data,info}=await sharp(bytes).ensureAlpha().raw().toBuffer({resolveWithObject:true});
        assert.deepEqual([info.width,info.height,info.channels],[width,height,4]);
        assert.deepEqual(data,samples);
    }
    assert.equal((await sharp(tagged).metadata()).density,300);
    const bounded = await read("bounded-srgb.png");
    assert.ok(readChunks(bounded).filter(([kind])=>kind==="IDAT").length>2);
    const raw = {width:boundedCase.width,height:boundedCase.height,channels:4};
    const noiseReference = await sharp(noise,{raw}).withIccProfile("srgb").png().toBuffer();
    for (const png of [bounded,noiseReference]) assert.deepEqual(await sharp(png).raw().toBuffer(),noise);
    console.log("Exact sRGB PNG, 300 dpi density, unchanged compressed pixels, bounded IDAT turns and Sharp reference verified");
}
function readChunks(bytes){
    const chunks=[];
    for (let at=8;at<bytes.length;) {
        const end=at+12+bytes.readUInt32BE(at);
        assert.ok(end<=bytes.length);
        const type=bytes.toString("ascii",at+4,at+8);
        assert.equal(crc32(bytes.subarray(at+4,end-4)),bytes.readUInt32BE(end-4),type);
        chunks.push([type,bytes.subarray(at+8,end-4)]);
        at=end;
    }
    return chunks;
}
