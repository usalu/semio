import assert from "node:assert/strict";
import { statfs } from "node:fs/promises";
import { join, relative } from "node:path";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";

const gen = join(import.meta.dirname, "🗑️generated");
const lock = preparePersistentPhysicalLockV1(join(gen, "jack-golden-dispatch.l"));
assert.ok(lock.tryLock("exclusive"), "Another golden watcher or driver owns dispatch");
const query = async (...args: string[]) => {
  const child = Bun.spawn(["repo", ...args, "--language=en"], { stdout: "pipe", stderr: "pipe" });
  const output = await new Response(child.stdout).text();
  const errors = await new Response(child.stderr).text();
  assert.equal(await child.exited, 0, errors);
  return JSON.parse(output);
};
try {
  for (const suffix of ["cargo.jsonl", "receipt.json", "test.log", "companion-test.log"]) assert.equal(await Bun.file(join(gen, `jack-golden-overlay-native-${suffix}`)).exists(), false, `Prior output exists: ${suffix}`);
  const deadline = Date.now() + 6 * 60 * 60 * 1000;
  while (Date.now() < deadline) {
    lock.verify();
    const [capacity, leases, disk] = await Promise.all([query("capacity", "status", "--json", "--summary"), query("leases", "status", "--json"), statfs(gen)]);
    const cargo = leases.holders.filter((x: {class:string}) => /^(cargo-custody|compiler-capacity)$/u.test(x.class));
    const freeGiB = disk.bavail * disk.bsize / 1024 ** 3;
    console.log(JSON.stringify({ at: new Date().toISOString(), headroom: capacity.headroomMegabytes, waiting: capacity.waitingRequests, freeGiB, cargoPids: [...new Set(cargo.map((x: {pid:number}) => x.pid))] }));
    if (capacity.sampleFresh && capacity.headroomMegabytes >= 2112 && capacity.waitingRequests === 0 && freeGiB >= 8 && cargo.length === 0) {
      const driver = relative(process.cwd(), join(import.meta.dirname, "jack-golden-native-driver.ts"));
      const proof = Bun.spawn(["repo", driver, "--check-overlay"], { stdout: "inherit", stderr: "inherit" });
      assert.equal(await proof.exited, 0, "Overlay custody proof failed");
      const child = Bun.spawn(["repo", "capacity", "run", "--memory=2112", "--cpu=1", "--jobs=1", "--language=en", "--queued-since=1798355382259", "--", "repo", driver, "--retry-overlay"], { stdout: "pipe", stderr: "pipe" });
      let entered = false;
      let tail = "";
      const timer = setTimeout(() => { if (!entered) child.kill("SIGTERM"); }, 5 * 60 * 1000);
      const relay = async (stream: ReadableStream<Uint8Array>, out: typeof process.stdout) => {
        for await (const chunk of stream.pipeThrough(new TextDecoderStream())) { tail = (tail + chunk).slice(-1024); if (tail.includes("source verified; Cargo entering")) entered = true; out.write(chunk); }
      };
      await Promise.all([relay(child.stdout, process.stdout), relay(child.stderr, process.stderr)]);
      const exit = await child.exited;
      clearTimeout(timer);
      console.log(JSON.stringify({ entered, exit }));
      assert.equal(exit, 0, "Golden run did not pass both exact gates");
      const result = await Bun.file(join(gen, "jack-golden-overlay-native-receipt.json")).json();
      assert.equal(result.test.reportVerified, true);
      assert.equal(result.companion.reportVerified, true);
      process.exitCode = 0;
      break;
    }
    await Bun.sleep(30_000);
  }
  if (Date.now() >= deadline) { console.error("Golden watcher expired without dispatch"); process.exitCode = 1; }
} finally {
  lock.close();
}
