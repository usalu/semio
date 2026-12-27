import {expect,test} from "bun:test";
import {gzipSync as thirdPartyGzip,gunzipSync as thirdPartyGunzip} from "fflate";
import vectors from "./🔣️.json";
import {encodeCheckpointRecordV1,decodeCheckpointRecordV1} from "../../../../🗜️codec/🟨️.mjs";

test("compressed owner records preserve bytes and reject corrupt or mis-sized data",()=>{
 for(const row of vectors.cases){
  const plain=Buffer.from(row.text),encoded=encodeCheckpointRecordV1(plain);
  expect(Buffer.from(thirdPartyGunzip(encoded.bytes))).toEqual(plain);
  expect(decodeCheckpointRecordV1(encoded.bytes,encoded.index,1024)).toEqual(plain);
  const external=thirdPartyGzip(plain,{level:1,mtime:0});
  const adopted=encodeCheckpointRecordV1(plain,()=>Buffer.from(external));
  expect(decodeCheckpointRecordV1(adopted.bytes,adopted.index,1024)).toEqual(plain);
  const bad=Buffer.from(encoded.bytes);bad[bad.length-1]^=1;
  expect(decodeCheckpointRecordV1(bad,encoded.index,1024)).toBeUndefined();
  expect(decodeCheckpointRecordV1(encoded.bytes,{...encoded.index,bytes:encoded.index.bytes+1},1024)).toBeUndefined();
  expect(decodeCheckpointRecordV1(encoded.bytes,{...encoded.index,plainHash:"0".repeat(64)},1024)).toBeUndefined();
  expect(decodeCheckpointRecordV1(encoded.bytes,{...encoded.index,plainBytes:encoded.index.plainBytes+1},1024)).toBeUndefined();
  if(plain.length)expect(decodeCheckpointRecordV1(encoded.bytes,{...encoded.index,plainBytes:plain.length-1},1024)).toBeUndefined();
  if(plain.length)expect(decodeCheckpointRecordV1(encoded.bytes,encoded.index,plain.length-1)).toBeUndefined();
 }
});
