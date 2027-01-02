import { createHash } from "node:crypto";
import { expect, test } from "bun:test";
import { Sha256Stream, hexLower } from "../🟦️.ts";

test("incremental SHA-256 agrees with Node across block boundaries", () => {
 for (const length of [0,1,55,56,63,64,65,127,128,129,257,4096]) {
  const bytes=Uint8Array.from({length},(_,i)=>(i*31+17)&255), expected=createHash("sha256").update(bytes).digest("hex");
  for (const size of [1,3,64,97,1024]) {
   const hash=new Sha256Stream();
   for(let at=0;at<bytes.length;at+=size)hash.update(bytes.subarray(at,at+size));
   expect(hexLower(hash.digest())).toBe(expected);
  }
 }
});
