import {expect,test} from "bun:test";
import {encodeSignedTypedDownloadV1,decodeBrowserActorHostEffectsV1} from "./typed-download-signed-publication-stage-dec13";
test("signed notification serializes token and metadata without a live port",()=>{
 const row={token:{receiver:0,operation:18446744073709551615n,generation:9n,sequence:2,attempt:3},metadata:{filename:"x.svg",mimeType:"image/svg+xml",encoding:"identity" as const,byteLength:3}};
 const bytes=encodeSignedTypedDownloadV1(row);
 expect(decodeBrowserActorHostEffectsV1([bytes])).toEqual([{downloadTypedOperation:{filename:"x.svg",mimeType:"image/svg+xml",encoding:"identity",origin:{receiver:0,operation:"18446744073709551615",generation:"9",sequence:2,attempt:3}}}]);
 expect(()=>encodeSignedTypedDownloadV1({...row,token:{...row.token,attempt:256}})).toThrow();
});
