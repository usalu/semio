#!/usr/bin/env repo
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {closeSync,constants,lstatSync,openSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {createIssuedResourceControlV1,receiveOrOpenScriptProcessInvocationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {acquireResourceLease,requireResourceLeaseReadCustodyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeImageInformationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts";

await receiveOrOpenScriptProcessInvocationV1(process.env,"norm-compiler-mount-holder",async invocation=>{
  assert.equal(process.argv[2],"--protect-active");
  const base=join(process.cwd(),".cache/b"),canonical=join(base,"r");
  const image=join(canonical,"fixed.dmg"),mount=join(canonical,"m");
  const receiptSha256="095ce4f2f2b522478ac21f19ad49c524aa40a4094b656dd214ca121af468a5ef";
  const directory=join(base,"c"),resource="native-fixed-image:"+canonical;
  const abort=new AbortController(),interrupt=()=>abort.abort();
  process.once("SIGINT",interrupt);
  process.once("SIGTERM",interrupt);
  const control=createIssuedResourceControlV1(invocation,"hold-original-compiler-mount",960000,abort.signal);
  const lease=await acquireResourceLease({directory,resource,mode:"shared",control,signal:control.signal,timeoutMs:180000});
  try {
    const verify=()=>{
      const fixed=lstatSync(image),root=lstatSync(mount);
      assert.ok(fixed.isFile()&&fixed.ino===354206509&&root.isDirectory()&&root.dev===16777247);
      assert.equal(createHash("sha256").update(readFileSync(join(canonical,"image.json"))).digest("hex"),receiptSha256);
      requireResourceLeaseReadCustodyV1(lease,directory,resource,control);
    };
    verify();
    const table=await readNativeImageInformationV1(base,control);
    const rows=Array.isArray(table.images)?table.images.filter(row=>row["image-path"]===image):[];
    assert.equal(rows.length,1);
    assert.equal(rows[0]["system-entities"].filter((entry:Record<string,unknown>)=>entry["mount-point"]===mount&&entry["dev-entry"]==="/dev/disk9s1").length,1);
    const marker=openSync(join(mount,"storage-events.jsonl"),constants.O_RDONLY|constants.O_NOFOLLOW);
    try {
      const expiration=performance.now()+Math.min(900000,(control.remainingMilliseconds()??901000)-1000);
      do {
        verify();
        console.log(JSON.stringify({canonical,receiptSha256,activeNativeRetryHold:true}));
        await delay(Math.min(60000,Math.max(0,expiration-performance.now())),undefined,{signal:control.signal});
      }while(performance.now()<expiration);
    }finally{closeSync(marker);}
  }finally{
    lease.release();
    process.removeListener("SIGINT",interrupt);
    process.removeListener("SIGTERM",interrupt);
  }
});
