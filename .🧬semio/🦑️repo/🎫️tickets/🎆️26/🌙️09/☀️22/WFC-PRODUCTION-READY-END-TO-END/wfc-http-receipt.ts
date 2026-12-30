import assert from "node:assert/strict";
import { createHash } from "node:crypto";

type ReceiptFile = Readonly<{path:string;bytes:number;sha256:string}>;
type RequestCase = Readonly<{request:string;receipt:string}>;
/** 🧾️ Compares actual decoded HTTP bodies with the already verified publication receipt. */
export async function assertHttpReceiptAssetsV1(origin:string, files:readonly ReceiptFile[], cases:readonly RequestCase[]):Promise<void> {
  const base=new URL(origin);
  assert.ok(base.protocol === "http:" || base.protocol === "https:");
  for(const row of cases){
    const matches=files.filter(file=>file.path===row.receipt);
    assert.equal(matches.length,1,"Receipt must list exactly one "+row.receipt);
    const url=new URL(row.request,base);
    assert.equal(url.origin,base.origin,"Asset request must stay on the verified host");
    const response=await fetch(url,{redirect:"manual"});
    assert.equal(response.status,200,"Asset response "+row.request);
    const bytes=Buffer.from(await response.arrayBuffer()), expected=matches[0]!;
    assert.equal(bytes.length,expected.bytes,"Asset length "+row.request);
    assert.equal(createHash("sha256").update(bytes).digest("hex"),expected.sha256,"Asset digest "+row.request);
  }
}
