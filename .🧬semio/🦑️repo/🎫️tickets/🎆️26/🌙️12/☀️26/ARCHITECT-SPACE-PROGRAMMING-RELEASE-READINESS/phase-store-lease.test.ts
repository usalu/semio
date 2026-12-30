import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { diskPhaseStoreV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/♻️phase-receipts/💾️disk-store/🟦️.ts";
import cases from "./phase-store-lease.json" with { type: "json" };

const workerCode = [
  'import { Database } from "bun:sqlite";',
  "const db = new Database(process.argv.at(-1));",
  'db.exec("BEGIN EXCLUSIVE");',
  'console.log("held");',
  "for await (const _ of Bun.stdin.stream()) {}",
  "db.close();",
].join("\n");

test.each(cases)("disk phases exclude a concurrent writer until owner $ownerExit", async row => {
  const parent = join(import.meta.dir, "🗑️generated");
  await mkdir(parent, { recursive: true });
  const sandbox = await mkdtemp(join(parent, "ph-"));
  const root = join(sandbox, "receipts");
  const store = diskPhaseStoreV1(root);
  let worker: ReturnType<typeof Bun.spawn> | undefined;
  try {
    await store.withLease(() => store.writeReceipt("phase", row.receipt, Uint8Array.of(42)));
    const child = Bun.spawn([process.execPath, "-e", workerCode, root + ".lease.sqlite"], { stdin: "pipe", stdout: "pipe", stderr: "inherit" });
    worker = child;
    const reader = child.stdout.getReader();
    try { expect(new TextDecoder().decode((await reader.read()).value)).toContain("held"); }
    finally { reader.releaseLock(); }
    const blocked = async () => { throw Error("the contender entered"); };
    await expect(store.withLease(blocked)).rejects.toThrow("phase store is held");
    await expect(store.writeReceipt("phase", "refused", Uint8Array.of(43))).rejects.toThrow("phase store is held");
    expect(store.discard(() => { throw Error("cleanup crossed a live owner"); })).toBe(false);
    expect(await store.readReceipt("phase")).toBe(row.receipt);
    if (row.ownerExit === "kill") child.kill();
    else child.stdin.end();
    await child.exited;
    worker = undefined;
    expect(await store.withLease(async () => store.readReceipt("phase"))).toBe(row.receipt);
    const pending = Promise.withResolvers<void>();
    let retired!: Promise<void>;
    await store.withLease(async () => {
      retired = pending.promise.then(() => store.writeReceipt("phase", "stale", Uint8Array.of(43)));
    });
    pending.resolve();
    await expect(retired).rejects.toThrow("Phase store writer has ended.");
    expect(await store.readReceipt("phase")).toBe(row.receipt);
    expect(store.discard()).toBe(true);
    expect(await store.readReceipt("phase")).toBeNull();
  } finally {
    worker?.kill();
    await worker?.exited;
    await rm(sandbox, { recursive: true, force: true });
  }
});
