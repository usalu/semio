import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import test from "node:test";
import sharp from "sharp";
const asset = JSON.parse(await readFile(new URL('../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🧪️tests/🔣️quality-source.json', import.meta.url)));
test("synthetic quality picture matches its hash, extent and pixel law", async () => {
 const png = Buffer.from(asset.source.data, "base64");
 assert.equal(createHash("sha256").update(png).digest("hex"), asset.source.hash);
 const {data,info} = await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 assert.deepEqual([info.width,info.height,info.channels],[3072,1,4]);
 for(let x=0;x<3072;x++)assert.deepEqual([...data.subarray(x*4,x*4+4)],[20,30,90,255]);
});
