/** 🧪️ Laws of the staged text's checksum: the digests come from an independent Python reading (`stage-test-on-workers-stage.py`, json and hashlib). */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import fixture from "./🔣️.json" with {type:"json"};
import {provenBytesV1,stagedDiskDigestV1,stagedTextDigestV1,stagedTextDriftV1,type StagedTextRowV1} from "../🟦️.ts";

const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),bytes=(text:string):Uint8Array=>new TextEncoder().encode(text);

test("the digest equals the independent one, whatever the order, and changes with a path, an operation or a content",()=>{
 for(const row of fixture.cases)expect(stagedTextDigestV1(row.entries as readonly StagedTextRowV1[]),row.name).toBe(row.digest);
 expect(fixture.cases[1]!.digest).toBe(fixture.cases[2]!.digest);
 expect(new Set(fixture.cases.map(row=>row.digest)).size).toBe(5);
});

test("bytes that are not the named ones are refused, and a file that differs, lacks or should be gone is named",async()=>{
 expect(await provenBytesV1(sha("a"),async()=>bytes("a"))).toEqual(bytes("a"));
 await expect(provenBytesV1(sha("a"),async()=>bytes("b"))).rejects.toThrow("arrived as");
 const entries=[{path:"w.ts",op:"write",after:sha("w")},{path:"d.ts",op:"delete"}] as const,disk=(files:Record<string,string>)=>(path:string)=>files[path]===undefined?undefined:bytes(files[path]!);
 expect(stagedTextDriftV1(entries,disk({"w.ts":"w"}))).toBeUndefined();
 expect(stagedTextDriftV1(entries,disk({"w.ts":"x"}))).toBe("w.ts");
 expect(stagedTextDriftV1(entries,disk({}))).toBe("w.ts");
 expect(stagedTextDriftV1(entries,disk({"w.ts":"w","d.ts":""}))).toBe("d.ts");
 expect(stagedDiskDigestV1(entries,disk({"w.ts":"w"}))).toBe(stagedTextDigestV1(entries));
 for(const files of [{"w.ts":"x"},{},{"w.ts":"w","d.ts":""}] as readonly Record<string,string>[])expect(stagedDiskDigestV1(entries,disk(files))).not.toBe(stagedTextDigestV1(entries));
});
