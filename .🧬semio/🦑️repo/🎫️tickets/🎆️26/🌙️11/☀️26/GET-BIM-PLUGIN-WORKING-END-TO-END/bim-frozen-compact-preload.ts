import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve,sep } from "node:path";
import { requireCheckoutSnapshotRootV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const {BIM_FROZEN_TEST_RECEIPT,BIM_FROZEN_TEST_PIN}=process.env;
assert.ok(BIM_FROZEN_TEST_RECEIPT&&/^[a-f0-9]{64}$/u.test(BIM_FROZEN_TEST_PIN??""),"Exact frozen test dependency receipt required");
const bytes=readFileSync(BIM_FROZEN_TEST_RECEIPT);
assert.equal(Bun.SHA256.hash(bytes,"hex"),BIM_FROZEN_TEST_PIN,"Frozen test dependency receipt changed");
const anchor=JSON.parse(bytes.toString("utf8"));
assert.equal(anchor.schema,"semio.bim.frozen-lock-input/v1");
const verified=await requireCheckoutSnapshotRootV1(anchor.snapshot,process.cwd());
assert.equal(verified.digest,anchor.sourceCut,"Frozen test dependency source cut changed");

const root=resolve(anchor.snapshot);
Bun.plugin({name:"bim-frozen-framework-test-dependencies",setup(builder){
  builder.onResolve({filter:/(?:^|\/)🧰️framework\//u},args=>{
    const start=args.path.indexOf("🧰️framework/");
    const path=resolve(root,args.path.slice(start));
    assert.ok(path.startsWith(root+sep+"🧰️framework"+sep),"Frozen test dependency escaped its framework");
    return {path};
  });
}});
