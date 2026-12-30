/** 🎨️ Proves that identical encoded PNG samples with different ICC profiles yield distinct sRGB paint. */
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { crc32 } from "node:zlib";
import { createHash } from "node:crypto";
import sharp from "sharp";

const [fixture, output] = process.argv.slice(2);
const law = JSON.parse(await readFile(fixture,"utf8"));
const {width,height,channels} = law;
const raw = {width,height,channels};
const samples = Buffer.from(law.samples);
await mkdir(output,{recursive:true});
const base = await sharp(samples,{raw}).png().toBuffer();
const normalized = [];
for (const name of law.sourceProfiles) {
    const independent = await sharp(samples,{raw}).withIccProfile(name).png().toBuffer();
    const profile = (await sharp(independent).metadata()).icc;
    assert.ok(profile?.length);
    const suffix = chunks(independent).find(part=>part.toString("ascii",4,8)==="iCCP");
    assert.ok(suffix);
    const originalParts = chunks(base);
    const original = Buffer.concat([base.subarray(0,8),originalParts[0],suffix,...originalParts.slice(1)]);
    assert.deepEqual((await sharp(original).metadata()).icc,profile);
    const preserved = await sharp(original,{ignoreIcc:true}).raw().toBuffer();
    const working = await sharp(original).withIccProfile(law.destProfile).png().toBuffer();
    const converted = await sharp(working,{ignoreIcc:true}).raw().toBuffer();
    assert.deepEqual(preserved,samples);
    normalized.push({name,profileSha256:createHash("sha256").update(profile).digest("hex"),converted:[...converted]});
    await writeFile(join(output,`${name}-original.png`),original);
    await writeFile(join(output,`${name}-working.png`),working);
    await writeFile(join(output,`${name}.icc`),profile);
}
assert.deepEqual(normalized[0].converted,[...samples]);
const p3 = normalized[1].converted;
const delta = at=>Math.max(...p3.slice(at*channels,(at+1)*channels).map((value,channel)=>Math.abs(value-samples[at*channels+channel])));
assert.ok(Array.from({length:width*height},(_,at)=>delta(at)).filter(value=>value>=4).length>=law.minimumChangedPixels);
for (const at of law.neutralIndices) assert.ok(delta(at)<=1);
const result = {normalized,raw:[...samples]};
await writeFile(join(output,"expected-interpretation.json"),JSON.stringify(result,null,2));
console.log(JSON.stringify(result));

function chunks(png) {
    const parts = [];
    for (let at=8;at<png.length;) {
        const length=png.readUInt32BE(at);
        const end=at+length+12;
        assert.ok(end<=png.length);
        const part = png.subarray(at,end);
        assert.equal(crc32(part.subarray(4,-4)),part.readUInt32BE(part.length-4));
        parts.push(part);
        at=end;
    }
    return parts;
}
