import assert from "node:assert/strict";
import { mkdtemp, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { acquireResourceLease, ResourceLeaseTimeoutErrorV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";

const args = process.argv.slice(2);
if (args.length === 2) {
  const [directory, mode] = args;
  const signal = AbortSignal.timeout(5_000);
  const resource = mode === "different" ? "pdf-release-probe:other" : "pdf-release-probe:writer";
  try {
    const lease = await acquireResourceLease({ directory, resource, mode: "exclusive", signal, timeoutMs: 300 });
    try {
      console.log("admitted");
      if (mode === "hold") await Bun.stdin.text();
    } finally { lease.release(); }
  } catch (error) {
    if (!(error instanceof ResourceLeaseTimeoutErrorV1)) throw error;
    console.log("refused");
  }
} else {
  assert.equal(args.length, 0);
  const root = resolve(import.meta.dir, "🗑️generated");
  const directory = await mkdtemp(join(root, "lr-"));
  await writeFile(join(directory, "fixture.json"), JSON.stringify({ scope: "synthetic release owner" }), { flag: "wx" });
  const start = (mode: string) => Bun.spawn([process.execPath, import.meta.path, directory, mode], {
    stdin: "pipe", stdout: "pipe", stderr: "pipe", env: { ...process.env, SEMIO_LEASE_REGISTRY_DIRECTORY: join(directory, "reg") },
  });
  const answer = async (mode: string) => {
    const child = start(mode);
    const [stdout, stderr, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
    assert.equal(status, 0, stderr);
    return stdout.trim();
  };
  const holder = start("hold");
  const reader = holder.stdout.getReader();
  try {
    const ready = await Promise.race([reader.read(), Bun.sleep(6_000).then(() => { throw Error("Lease fixture holder did not answer"); })]);
    assert.equal(new TextDecoder().decode(ready.value).trim(), "admitted");
    assert.equal(await answer("same"), "refused");
    assert.equal(await answer("different"), "admitted");
    holder.stdin.end();
    assert.equal(await holder.exited, 0, await new Response(holder.stderr).text());
    assert.equal(await answer("same"), "admitted");
    console.log("actual repo lease fenced the same release writer across processes");
  } finally { reader.releaseLock(); if (holder.exitCode === null) holder.kill(); }
}
