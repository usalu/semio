/** ⏱️ Times the steps the cache server takes before it listens, and the scheduled phases of its first collection, on an empty served folder against the host store of this machine: repo <this file> <root> [casRoot] */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = process.argv[2]!, build = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
let last = performance.now();
const note = (step: string) => { const now = performance.now(); console.log(((now - last) / 1000).toFixed(2).padStart(7), "s", step); last = now; };
const { createCasStoreV1, casRootV1 } = await import(join(build, "🗄️cas/🗃️store/🟦️.ts"));
const { RemoteCacheStoreV1 } = await import(join(build, "🌐️remote-cache/💾️store/🟦️.ts"));
const { remoteCacheBlobBoundV1 } = await import(join(build, "🌐️remote-cache/🖥️server/🟦️.ts"));
const { readRemoteCachePolicyV1 } = await import(join(build, "🌐️remote-cache/🟦️.ts"));
const policy = readRemoteCachePolicyV1().server;
note("import");
const host = createCasStoreV1({ root: process.argv[3] ?? casRootV1(process.env) });
const directory = mkdtempSync(join(tmpdir(), "rcache-phases-"));
const store = await RemoteCacheStoreV1.open({ directory, host, maximumBytes: 1048576, maximumEntryBytes: 524288, maximumAgeMilliseconds: 86400000, startupScan: "background", blobBoundBytes: (upload: unknown) => remoteCacheBlobBoundV1(host, policy.blobSharePercent, undefined, policy.blobRoom, undefined, upload) });
note("open (returns before the scan)");
await remoteCacheBlobBoundV1(host, policy.blobSharePercent, undefined, policy.blobRoom);
note("blob bound of the host store (needs its census)");
store.observeHeap(() => process.memoryUsage().heapUsed);
await store.indexed();
note("scan and first collection");
for (const [name, row] of Object.entries(store.phases()) as [string, { milliseconds: number }][]) console.log("          phase", name, (row.milliseconds / 1000).toFixed(2), "s");
await store.close();
note("close");
rmSync(directory, { recursive: true, force: true });
