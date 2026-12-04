import { test, expect } from "bun:test";
import { mkdtemp, mkdir, rm } from "node:fs/promises";
import { join, resolve } from "node:path";

const framework = resolve("🧰️framework/🔨️modules/🏃️process");
const issuer = await import(join(framework,"📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
const leases = await import(join(framework,"🔒️leases/🟦️.ts"));

test("real shared custody excludes a pending writer and releases on active cancellation", async () => {
  const generated = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/VERIFY-EVERY-FEATURE-END-TO-END/🗑️generated");
  await mkdir(generated,{recursive:true});
  const directory = await mkdtemp(join(generated,"custody-"));
  try {
    await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"held-custody-fixture",maximumElapsedMilliseconds:30000},{workspaceRoot:process.cwd()},Date.now()), async original => {
      const parent = issuer.createIssuedResourceControlV1(original,"held-custody-fixture",0);
      const abort = new AbortController();
      const active = issuer.createRequestedIssuedResourceControlV1(parent,0,abort.signal);
      const reader = await leases.acquireQueuedResourceLease({directory,resource:"fixture",mode:"shared",owner:"reader",signal:active.signal,control:active});
      let writerEntered = false;
      const writer = leases.acquireQueuedResourceLease({directory,resource:"fixture",mode:"exclusive",owner:"writer",signal:parent.signal,control:parent}).then(lease=>{writerEntered=true;return lease;});
      try {
        await new Promise(done=>setTimeout(done,100));
        expect(writerEntered).toBe(false);
        leases.checkResourceLeaseControl(active);
        abort.abort(Error("cancel active callback"));
        expect(()=>leases.checkResourceLeaseControl(active)).toThrow("cancel active callback");
        expect(writerEntered).toBe(false);
      } finally { reader.release(); }
      const granted = await writer;
      expect(writerEntered).toBe(true);
      granted.release();
    });
  } finally { await rm(directory,{recursive:true,force:true}); }
},30000);