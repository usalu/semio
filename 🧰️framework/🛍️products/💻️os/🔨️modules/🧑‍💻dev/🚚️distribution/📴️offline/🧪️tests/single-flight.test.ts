import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createContext, Script } from "node:vm";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import law from "./single-flight.json" with { type: "json" };
const bytes = new TextEncoder().encode(law.text);
const file = { path: law.name, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
const base = "https://release.invalid/";
function setup() { const values = new Map<string, Response>(); return { values, store: { match: async (key: string) => values.get(key)?.clone(), put: async (key: string, value: Response) => { values.set(key, value); } } }; }
test("same-generation verified fill shares work and cancellation does not stop another caller", async () => {
 const { store, values } = setup(), flights = new Map(); let count = 0, release!: () => void;
 const gate = new Promise<void>(resolve => { release = resolve; });
 const fetchFile = async () => { count++; await gate; return new Response(bytes); };
 const a = new AbortController(), b = new AbortController(), opts = { store, base, flights, fetchFile, lanes: 1 };
 const first = fillReleaseV1({ files: [file] }, { ...opts, signal: a.signal }); const second = fillReleaseV1({ files: [file] }, { ...opts, signal: b.signal });
 await Promise.resolve(); await Promise.resolve(); a.abort(); release();
 await expect(first).rejects.toMatchObject({ name: "AbortError" }); await second;
 expect(count).toBe(1); expect(values.size).toBe(1); expect(await [...values.values()][0]!.clone().text()).toBe(law.text);
});
test("a failed shared fill is retryable and never cached", async () => {
 const { store, values } = setup(), flights = new Map(); let count = 0;
 const opts = { store, base, flights, lanes: 1, fetchFile: async () => { count++; return new Response(count === 1 ? "wrong" : law.text); } };
 await expect(fillReleaseV1({ files: [file] }, opts)).rejects.toThrow("release.digest-mismatch"); expect(values.size).toBe(0);
 await fillReleaseV1({ files: [file] }, opts); expect(count).toBe(2); expect(values.size).toBe(1);
});

test("foreground and background worker requests share one verified fetch and independent response bodies", async () => {
 const { store } = setup(), listeners = new Map<string, (event: any) => void>(); let calls = 0, release!: () => void;
 const gate = new Promise<void>(resolve => { release = resolve; });
 const self = { location: { href: base + "semio-offline.js" }, registration: { active: null, update: async () => {} }, clients: { matchAll: async () => [], claim: async () => {} }, addEventListener: (name: string, fn: (event: any) => void) => listeners.set(name, fn) };
 const realm = createContext({ self, caches: { open: async () => store }, fetch: async () => { calls++; await gate; return new Response(bytes); }, Blob, Response, URL, crypto, AbortController, AbortSignal, Uint8Array, setTimeout, clearTimeout, console });
 const fill = readFileSync(new URL("../../🪣️fill/🟨️.js", import.meta.url), "utf8").replace("export async function", "async function");
 const worker = readFileSync(new URL("../🟨️.js", import.meta.url), "utf8");
 new Script("const RELEASE = " + JSON.stringify({ files: [file] }) + ";\n" + fill + "\n" + worker).runInContext(realm);
 const dispatch = (name: string, event: Record<string, unknown>) => { let task!: Promise<any>; listeners.get(name)!({ ...event, waitUntil: (value: Promise<any>) => { task = value; }, respondWith: (value: Promise<any>) => { const lifetime = task; task = value.then(async response => { await lifetime; return response; }); } }); return task; };
 const background = dispatch("message", { data: { type: "semio.rest" } });
 await new Promise(resolve => setTimeout(resolve, 0));
 const first = dispatch("fetch", { request: new Request(base + law.name) });
 const second = dispatch("fetch", { request: new Request(base + law.name) });
 await new Promise(resolve => setTimeout(resolve, 0)); expect(calls).toBe(1); release();
 const [a, b] = await Promise.all([first, second]); await background;
 expect(await a.text()).toBe(law.text); expect(await b.text()).toBe(law.text); expect(calls).toBe(1);
});
test("independent worker generations do not share in-flight authority", async () => {
 const { store } = setup(); let count = 0, release!: () => void; const gate = new Promise<void>(resolve => { release = resolve; });
 const fetchFile = async () => { count++; await gate; return new Response(bytes); };
 const a = fillReleaseV1({ files: [file] }, { store, base, flights: new Map(), fetchFile, lanes: 1 });
 const b = fillReleaseV1({ files: [file] }, { store, base, flights: new Map(), fetchFile, lanes: 1 });
 await Promise.resolve(); await Promise.resolve(); expect(count).toBe(2); release(); await Promise.all([a, b]);
});

test("last cancelled waiter aborts its fetch and a later waiter retries", async () => {
 const { store, values } = setup(), flights = new Map(), a = new AbortController(), b = new AbortController(); let calls = 0, aborted = false;
 const fetchFile = async (_url: string, options: { signal: AbortSignal }) => { calls++; if (calls > 1) return new Response(bytes); return await new Promise<Response>((_resolve, reject) => { options.signal.addEventListener("abort", () => { aborted = true; reject(options.signal.reason); }, { once: true }); }); };
 const opts = { store, base, flights, fetchFile, lanes: 1 };
 const one = fillReleaseV1({ files: [file] }, { ...opts, signal: a.signal }), two = fillReleaseV1({ files: [file] }, { ...opts, signal: b.signal });
 const outcomes = Promise.allSettled([one, two]); await Promise.resolve(); await Promise.resolve(); a.abort(); b.abort();
 expect((await outcomes).every(result => result.status === "rejected")).toBe(true); expect(aborted).toBe(true); expect(values.size).toBe(0);
 await fillReleaseV1({ files: [file] }, opts); expect(calls).toBe(2); expect(values.size).toBe(1);
});

test("a failing progress callback does not fail another shared caller", async () => {
 const { store } = setup(), flights = new Map(), failure = new Error("progress refused"); let calls = 0;
 const opts = { store, base, flights, lanes: 1, fetchFile: async () => { calls++; return new Response(bytes); } };
 const one = fillReleaseV1({ files: [file] }, { ...opts, progress: () => { throw failure; } });
 const two = fillReleaseV1({ files: [file] }, opts);
 await expect(one).rejects.toBe(failure); await two; expect(calls).toBe(1);
});

test("an abandoned flight cannot clear a newer flight for the same key", async () => {
 const { store, values } = setup(), flights = new Map(), abort = new AbortController(); let calls = 0, releaseOld!: () => void, releaseNew!: () => void;
 const oldGate = new Promise<void>(resolve => { releaseOld = resolve; }), newGate = new Promise<void>(resolve => { releaseNew = resolve; });
 const fetchFile = async () => { const call = ++calls; await (call === 1 ? oldGate : newGate); return new Response(bytes); };
 const opts = { store, base, flights, fetchFile, lanes: 1 };
 const old = fillReleaseV1({ files: [file] }, { ...opts, signal: abort.signal }); const oldOutcome = old.catch(error => error);
 await Promise.resolve(); await Promise.resolve(); abort.abort(); expect((await oldOutcome).name).toBe("AbortError");
 const fresh = fillReleaseV1({ files: [file] }, opts); await Promise.resolve(); await Promise.resolve(); expect(calls).toBe(2);
 releaseOld(); await new Promise(resolve => setTimeout(resolve, 0));
 const joined = fillReleaseV1({ files: [file] }, opts); await Promise.resolve(); expect(calls).toBe(2); releaseNew();
 await Promise.all([fresh, joined]); expect(values.size).toBe(1); expect(await [...values.values()][0]!.clone().text()).toBe(law.text);
});

test("cache publication failure clears the flight for a later retry", async () => {
 const { store, values } = setup(), original = store.put; let puts = 0, calls = 0;
 store.put = async (key, response) => { if (++puts === 1) throw new Error("cache refused"); await original(key, response); };
 const opts = { store, base, flights: new Map(), lanes: 1, fetchFile: async () => { calls++; return new Response(bytes); } };
 await expect(fillReleaseV1({ files: [file] }, opts)).rejects.toThrow("cache refused"); expect(values.size).toBe(0);
 await fillReleaseV1({ files: [file] }, opts); expect(calls).toBe(2); expect(values.size).toBe(1);
});
