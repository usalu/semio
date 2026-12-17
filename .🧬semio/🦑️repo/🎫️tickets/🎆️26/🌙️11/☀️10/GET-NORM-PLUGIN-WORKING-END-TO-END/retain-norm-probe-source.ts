#!/usr/bin/env repo
import assert from "node:assert/strict";
import {setTimeout as delay} from "node:timers/promises";
import {withExistingCheckoutSnapshotV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [root,digest]=process.argv.slice(2);
assert.match(digest??"",/^[a-f0-9]{64}$/);
assert.equal(root,"/Users/ueli/.l/3f08/c/"+digest!.slice(0,12));
const abort=new AbortController(),interrupt=()=>abort.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);
try{
 await withExistingCheckoutSnapshotV1(process.cwd(),root!,abort.signal,async snapshot=>{
  assert.equal(snapshot.digest,digest);
  console.log(JSON.stringify({retainedSourceRoot:snapshot.root,retainedSourceDigest:snapshot.digest,maximumMilliseconds:600000}));
  await delay(600000,undefined,{signal:abort.signal});
 });
}finally{
 process.removeListener("SIGINT",interrupt);
 process.removeListener("SIGTERM",interrupt);
}
