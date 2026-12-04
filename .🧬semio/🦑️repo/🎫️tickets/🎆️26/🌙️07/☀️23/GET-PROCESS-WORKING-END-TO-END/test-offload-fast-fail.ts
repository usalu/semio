/** 🧪 Check fast store refusal and sibling cancellation without a fleet. */
import { test, expect } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../..");
const base = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution");
const { httpRemoteExecutionContentV1, outageTolerantRemoteExecutionContentV1, RemoteExecutionContentErrorV1 } = await import(join(base, "🗄️content/🟦️.ts"));
const { shipOffloadActionV1 } = await import(join(base, "🚀️offload/📜️action/🟦️.ts"));
const full = () => new RemoteExecutionContentErrorV1(8, "Content store answered 507 for cas/example", undefined, 507);
const deadline = <T>(work: Promise<T>) => Promise.race([work, new Promise<never>((_, reject) => setTimeout(() => reject(Error("slow failure")), 400))]);

test("requester does not retry actual 507 but worker-default retains recovery", async () => {
 let calls = 0;
 const baseStore = { has: async () => { if (calls++ === 0) throw full(); return true; }, missing: async () => [], read: async () => undefined, stream: async () => undefined, write: async () => {}, readActionResult: async () => undefined, writeActionResult: async () => {} };
 const outage = { seconds: 1, initialMilliseconds: 1, maximumMilliseconds: 1 };
 const requester = outageTolerantRemoteExecutionContentV1(baseStore, { ...outage, retryStoreFull: false });
 await expect(requester.has("", "a".repeat(64))).rejects.toMatchObject({ status: 507 });
 expect(calls).toBe(1);
 calls = 0;
 expect(await outageTolerantRemoteExecutionContentV1(baseStore, outage).has("", "a".repeat(64))).toBe(true);
 expect(calls).toBe(2);
});

test("requester still retries transient store unavailability", async () => {
 let calls = 0;
 const baseStore = { has: async () => { if (calls++ === 0) throw new RemoteExecutionContentErrorV1(14, "busy", undefined, 503); return true; }, missing: async () => [], read: async () => undefined, stream: async () => undefined, write: async () => {}, readActionResult: async () => undefined, writeActionResult: async () => {} };
 const requester = outageTolerantRemoteExecutionContentV1(baseStore, {seconds:1,initialMilliseconds:1,maximumMilliseconds:1,retryStoreFull:false});
 expect(await requester.has("", "a".repeat(64))).toBe(true); expect(calls).toBe(2);
});

for (const status of [503, 507]) test(`one failed CAS probe aborts its pending siblings and preserves ${status}`, async () => {
 let aborted = false; const controller = new AbortController();
 const fetcher = (async (input: string, init: RequestInit) => {
  if (input.endsWith("a".repeat(64))) { await Bun.sleep(10); return new Response("unavailable", { status }); }
  return await new Promise<Response>((_, reject) => init.signal!.addEventListener("abort", () => { aborted = true; reject(Error("aborted")); }, { once: true }));
 }) as unknown as typeof fetch;
 const content = httpRemoteExecutionContentV1({ endpoint: "http://store.invalid", fetch: fetcher, retries: 0 });
 try {
  const error = await deadline(content.missing("", [{hash:"a".repeat(64),size:1},{hash:"b".repeat(64),size:1}], controller.signal)).catch(error => error);
  expect(error).toMatchObject({ status }); expect(aborted).toBe(true);
 } finally { controller.abort(); }
});

for (const status of [503, 507]) test(`one failed ${status} upload aborts siblings and releases its lease`, async () => {
 const dir = mkdtempSync(join(import.meta.dir, "🗑️generated", "upload-test-"));
 let aborted = false, writes = 0, released = false, active = 0, activeAtRelease = -1; const controller = new AbortController();
 try {
  const paths = [join(dir,"a"),join(dir,"b")]; paths.forEach((path,index)=>writeFileSync(path,String(index)));
  const store = { missing: async (_i: string, digests: unknown[]) => digests, write: async (_i: string, _d: unknown, _s: unknown, signal: AbortSignal) => {
   active++;
   try {
    if (writes++ === 0) { await Bun.sleep(10); throw new RemoteExecutionContentErrorV1(status === 507 ? 8 : 14, `Content store answered ${status}`, undefined, status); }
    await new Promise<void>((_, reject) => signal.addEventListener("abort", () => { aborted = true; reject(Error("aborted")); }, { once: true }));
   } finally { active--; }
  }, release: async () => { activeAtRelease = active; released = true; } };
  const spec = { files: new Map(paths.map((path,index)=>[String(index),path])), arguments:["tool"], environment:[], outputPaths:[], seconds:1 };
  const error = await deadline(shipOffloadActionV1({ spec, content: store as never, instance:"", platform:[], signal:controller.signal })).catch(error => error);
  expect(error).toMatchObject({ status }); expect(aborted).toBe(true); expect(released).toBe(true); expect(activeAtRelease).toBe(0);
  const completedWrites = writes; await Bun.sleep(20); expect(writes).toBe(completedWrites);
 } finally { controller.abort(); rmSync(dir,{recursive:true,force:true}); }
});

test("cancelled parent aborts pending probes without starting more", async () => {
 const controller = new AbortController(); let calls = 0, aborted = 0;
 const fetcher = (async (_input: string, init: RequestInit) => {
  calls++;
  return await new Promise<Response>((_, reject) => init.signal!.addEventListener("abort", () => { aborted++; reject(Error("aborted")); }, { once: true }));
 }) as unknown as typeof fetch;
 const content = httpRemoteExecutionContentV1({ endpoint: "http://store.invalid", fetch: fetcher, retries: 0, concurrency: 2 });
 const pending = content.missing("", ["a", "b", "c"].map(name => ({hash:name.repeat(64),size:1})), controller.signal);
 await Bun.sleep(5); controller.abort();
 await expect(deadline(pending)).rejects.toBeDefined(); expect(calls).toBe(2); expect(aborted).toBe(2);
});

test("successful CAS probes preserve bearer authentication, lease and missing results", async () => {
 const seen: { authorization: string | null; lease: string | null }[] = [];
 const fetcher = (async (input: string, init: RequestInit) => {
  const headers = new Headers(init.headers); seen.push({ authorization: headers.get("authorization"), lease: headers.get("x-semio-lease") });
  return new Response(null, { status: input.endsWith("a".repeat(64)) ? 200 : 404 });
 }) as unknown as typeof fetch;
 const content = httpRemoteExecutionContentV1({ endpoint: "http://store.invalid", token: "secret", fetch: fetcher, retries: 0 });
 const missing = await content.missing("", [{hash:"a".repeat(64),size:1},{hash:"b".repeat(64),size:1}], undefined, "input:lease");
 expect(missing.map(row => row.hash)).toEqual(["b".repeat(64)]);
 expect(seen).toHaveLength(2); expect(seen.every(row => row.authorization === "Bearer secret" && row.lease === "input:lease")).toBe(true);
});

test("abort interrupts backoff for retries instead of issuing another request", async () => {
 const controller = new AbortController(); let calls = 0;
 const fetcher = (async () => { calls++; return new Response("Busy", {status:503,headers:{"retry-after":"1"}}); }) as unknown as typeof fetch;
 const content = httpRemoteExecutionContentV1({ endpoint:"http://store.invalid", fetch:fetcher, retries:3 });
 const pending = content.has("", "a".repeat(64), controller.signal);
 await Bun.sleep(10); controller.abort();
 await expect(deadline(pending)).rejects.toBeDefined(); expect(calls).toBe(1);
});

test("cancellation interrupts the longer outage retry pause", async () => {
 const controller = new AbortController(); let calls = 0;
 const baseStore = { has: async () => { calls++; throw new RemoteExecutionContentErrorV1(14, "unreachable"); }, missing: async () => [], read: async () => undefined, stream: async () => undefined, write: async () => {}, readActionResult: async () => undefined, writeActionResult: async () => {} };
 const content = outageTolerantRemoteExecutionContentV1(baseStore, {seconds:60, initialMilliseconds:10000, maximumMilliseconds:10000});
 const pending = content.has("", "a".repeat(64), controller.signal);
 await Bun.sleep(10); controller.abort();
 await expect(deadline(pending)).rejects.toBeDefined(); expect(calls).toBe(1);
});
