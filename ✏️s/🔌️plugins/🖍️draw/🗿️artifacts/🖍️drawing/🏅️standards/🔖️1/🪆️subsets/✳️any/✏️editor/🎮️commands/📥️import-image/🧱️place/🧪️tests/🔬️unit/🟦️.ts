/** 🧪️ The shared content-name literals agree with an independent SHA-256. */
import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {PNG} from "pngjs";
import fixture from "../../🧫️fixtures/🔣️.json";

const word=(value:number,bytes:4|8)=>{const out=Buffer.alloc(bytes);if(bytes===4)out.writeUInt32BE(value);else out.writeBigUInt64BE(BigInt(value));return out;};
const sha=(...parts:(string|Buffer)[])=>parts.reduce((hash,part)=>hash.update(part),createHash("sha256")).digest("hex");

test("asset and layer names match an independent oracle",()=>{
 for(const row of fixture.assets){
  const file=Buffer.from(row.source.data,"base64"),picture=PNG.sync.read(file);
  expect([picture.width,picture.height,...picture.data]).toEqual([row.width,row.height,...row.rgba]);
  expect([sha(file),"image-asset-"+sha(file)]).toEqual([row.source.hash,row.id]);
 }
 for(const row of fixture.layers){const seed=Buffer.from(row.seed,"utf8");expect("layer-"+sha("semio.draw.image-batch/v1","layer",word(seed.length,8),seed,word(row.index,8))).toBe(row.id);}
});
