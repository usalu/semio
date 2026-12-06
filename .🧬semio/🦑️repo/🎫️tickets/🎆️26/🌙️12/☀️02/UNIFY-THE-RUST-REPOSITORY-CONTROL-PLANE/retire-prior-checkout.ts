import {strict as assert} from "node:assert";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {statfs,writeFile} from "node:fs/promises";
const origin=process.env.SEMIO_SOURCE_ORIGIN!,prior=process.env.SEMIO_PREVIOUS_CUT!,keep=process.env.SEMIO_VERIFIED_SUCCESSOR!;
const owner=await import(pathToFileURL(join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
const state=join(origin,".cache"),base=join(state,"s");
assert(/^[a-f0-9]{12}$/u.test(prior)&&/^[a-f0-9]{12}$/u.test(keep)&&prior!==keep);
const from=await owner.requireCheckoutSnapshotRootV1(join(base,prior),origin),to=await owner.requireCheckoutSnapshotRootV1(join(base,keep),origin);
await owner.holdCheckoutSnapshotV1(origin,keep,state);
async function available(){const info=await statfs(base);return info.bavail*info.bsize;}
const before=await available();
const removed=await owner.retireCheckoutSnapshotV1({workspace:origin,state,id:prior})?[prior]:[];
assert.equal((await owner.requireCheckoutSnapshotRootV1(join(base,keep),origin)).digest,to.digest);
const result={prior:from.digest,successor:to.digest,removed,before,after:await available()};
console.log(JSON.stringify(result));
await writeFile(process.env.SEMIO_CAPTURE_REPORT!,JSON.stringify(result));
