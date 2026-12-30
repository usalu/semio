/** 🧪️ Creates independently decoded JPEG acceptance cases and exact entropy failures. */
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import sharp from "sharp";

const folder = process.argv[2];
await mkdir(folder, {recursive: true});
const rows = [];
const marker = (code, payload) => Buffer.from([255, code, (payload.length + 2) >> 8, (payload.length + 2) & 255, ...payload]);
const app = marker(224, [74, 70, 73, 70, 0, 1, 1, 0, 0, 1, 0, 1, 0, 0]);
const soi = Buffer.from([255,216]);
const eoi = Buffer.from([255,217]);

async function add(name, source, expectation, dimensions, pixels) {
    if (expectation === "invalid") {
        if (name !== "trailing") await assert.rejects(() => sharp(source, {failOn: "warning"}).raw().toBuffer(), name);
    } else {
        const {data, info} = await sharp(source).toColourspace("srgb").removeAlpha().raw().toBuffer({resolveWithObject: true});
        assert.deepEqual([info.width, info.height], dimensions);
        if (pixels) {
            for (const [x, y, expected] of pixels) {
                const offset = (y * info.width + x) * 3;
                assert.ok([...data.subarray(offset, offset + 3)].every((value, i) => Math.abs(value - expected[i]) <= 4), name);
            }
        }
    }
    await writeFile(join(folder, name + ".jpg"), source);
    rows.push([name,expectation,...(dimensions ?? [0,0])].join("	"));
}

const source = (width, height) => {
    const data = Buffer.alloc(width * height * 3);
    const middle = Math.floor(height / 2) * width * 3;
    data.fill(Buffer.from([204,39,59]), 0, middle);
    data.fill(Buffer.from([34,157,76]), middle);
    return sharp(data, {raw: {width,height,channels: 3}});
};
const jfif = image => image[2] === 255 && image[3] === 224 ? image : Buffer.concat([soi,app,image.subarray(2)]);
for (const sampling of ["4:2:0","4:4:4"]) {
    const full = jfif(await source(2481,3508).jpeg({quality: 97,chromaSubsampling: sampling}).toBuffer());
    await add(sampling === "4:2:0" ? "a4-ycbcr-420" : "a4-ycbcr-444", full, "ycbcr", [2481,3508], [[20,20,[204,39,59]],[20,2000,[34,157,76]]]);
}
const gray = jfif(await source(19,15).toColourspace("b-w").jpeg().toBuffer());
await add("gray", gray, "gray", [19,15]);
const base = jfif(await source(64,48).jpeg().toBuffer());
const findScan = data => {
    for (let at = 2; at < data.length;) {
        const next = at + 2 + data.readUInt16BE(at+2);
        if (data[at+1] === 218) return next;
        at = next;
    }
    throw Error("No JPEG scan");
};
for (const [name, data] of [
    ["exif", await source(64,48).withMetadata({orientation: 6}).jpeg().toBuffer()],
    ["icc", await source(64,48).withIccProfile("srgb").jpeg().toBuffer()],
    ["progressive", jfif(await source(64,48).jpeg({progressive: true}).toBuffer())],
    ["cmyk", await source(64,48).toColourspace("cmyk").jpeg().toBuffer()],
    ["adobe", Buffer.concat([soi,marker(238,[65,100,111,98,101,0,100,0,0,0,0,0]),base.subarray(2)])],
    ["ambiguous-no-jfif", Buffer.concat([soi,base.subarray(2+app.length)])],
]) await add(name, data, "unsupported", [64,48]);

const scan = findScan(base);
await add("no-entropy", Buffer.concat([base.subarray(0,scan),eoi]), "invalid");
await add("no-eoi", base.subarray(0,-2), "invalid");
await add("trailing", Buffer.concat([base, Buffer.from([0])]), "invalid");

const dqt = marker(219,[0,...Array(64).fill(1)]);
const dht = marker(196,[0,1,...Array(15).fill(0),0,16,1,...Array(15).fill(0),0]);
const sof = marker(192,[8,0,8,0,16,1,1,17,0]);
const sos = marker(218,[1,1,0,0,63,0]);
const dri = marker(221,[0,1]);
const restart = Buffer.concat([soi,app,dqt,dht,sof,dri,sos,Buffer.from([63,255,208,63]),eoi]);
await add("restart", restart, "gray", [16,8], [[4,4,[128,128,128]],[12,4,[128,128,128]]]);
const badRestart = Buffer.from(restart);
badRestart[badRestart.length-4] = 209;
await add("wrong-restart", badRestart, "noncanonical", [16,8]);
const badPadding = Buffer.from(restart);
badPadding[badPadding.length-3] = 62;
await add("bad-padding", badPadding, "noncanonical", [16,8]);
await writeFile(join(folder,"cases.tsv"), rows.join("\n") + "\n");
console.log("Sharp independently confirmed", rows.length, "JPEG fixtures");
