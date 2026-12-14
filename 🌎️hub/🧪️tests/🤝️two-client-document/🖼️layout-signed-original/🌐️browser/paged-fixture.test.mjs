import {test} from "node:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {signedPagedImageFixtureV1} from "./paged-fixture.mjs";
import law from "./paged-fixture.json" with {type:"json"};
const require=createRequire(import.meta.url),sharp=require("sharp"),{blake3}=require("@noble/hashes/blake3.js");
test("paged original has exact independent image and address oracles",async()=>{
 const fixture=signedPagedImageFixtureV1(),bytes=Buffer.from(fixture.base64,"base64");
 assert.equal(bytes.length,law.bytes);assert.equal(createHash("sha256").update(bytes).digest("hex"),law.sha256);
 assert.equal(Buffer.from(blake3(bytes)).toString("hex"),law.blake3);assert.equal(fixture.address,"blake3:"+law.blake3);
 const {data,info}=await sharp(bytes).ensureAlpha().raw().toBuffer({resolveWithObject:true});assert.deepEqual([info.width,info.height,info.channels],[law.width,law.height,4]);
 for(let y=0;y<law.height;y++)for(let x=0;x<law.width;x++){const expected=law.colors[((x>>3)+(y>>3))%2];assert.deepEqual([...data.subarray((y*law.width+x)*4,(y*law.width+x+1)*4)],expected);}
 assert.equal(Math.ceil(bytes.length/law.mediaPageBytes),7);assert.equal(Math.ceil(bytes.length/law.hubPageBytes),2);assert.deepEqual(signedPagedImageFixtureV1(),fixture);
});
