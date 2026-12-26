/** 🧪️ Runs the storage cases of `routes.js` against a small in-memory IndexedDB with a byte quota: `repo test-file <this file>`. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { runRouteCases } from "./routes-cases.js";

type Stores = Map<string, Map<string, unknown>>;

/** 🗄️ Enough of IndexedDB for the routes: serial transactions that commit or abort as a whole, and a quota on the `documents` bytes. */
function standIn() {
  let committed: Stores = new Map(), quota = Infinity, queue: Promise<unknown> = Promise.resolve();
  const names: string[] = [];
  const database = {
    objectStoreNames: { contains: (name: string) => names.includes(name) },
    createObjectStore: (name: string) => (names.push(name), committed.set(name, new Map())),
    close: () => undefined,
    transaction: () => {
      let pending = 0, aborted = false, ended = false, working: Stores, release: () => void;
      const transaction: Record<string, any> = { error: null };
      const turn = queue.then(() => { working = new Map([...committed].map(([name, rows]) => [name, new Map(rows)])); });
      queue = queue.then(() => new Promise<void>((done) => { release = done; }));
      const finish = () => setTimeout(() => {
        if (pending > 0 || ended) return;
        ended = true;
        const bytes = [...(working.get("documents")?.values() ?? [])].reduce<number>((sum, value) => sum + (value as ArrayBuffer).byteLength, 0);
        if (!aborted && bytes > quota) (aborted = true), (transaction.error = new DOMException("full", "QuotaExceededError"));
        if (aborted) transaction.onabort?.(); else (committed = working), transaction.oncomplete?.();
        release();
      }, 0);
      const request = (run: (rows: Map<string, unknown>) => unknown, name: string) => {
        const result: Record<string, any> = {};
        pending++;
        void turn.then(() => setTimeout(() => {
          pending--;
          if (!aborted) {
            const answer = run(working.get(name)!);
            result.onsuccess?.({ target: { result: answer } });
          }
          setTimeout(finish, 0);
        }, 0));
        return result;
      };
      transaction.abort = () => { aborted = true; };
      transaction.objectStore = (name: string) => ({
        get: (key: string) => request((rows) => structuredClone(rows.get(key)), name),
        getAllKeys: () => request((rows) => [...rows.keys()], name),
        put: (value: unknown, key: string) => request((rows) => void rows.set(key, structuredClone(value)), name),
        delete: (key: string) => request((rows) => void rows.delete(key), name),
      });
      return transaction;
    },
  };
  return {
    indexedDB: { open: () => { const request: Record<string, any> = { result: database }; setTimeout(() => (request.onupgradeneeded?.(), request.onsuccess?.()), 0); return request; } },
    quota: (bytes: number, parameters?: URLSearchParams) => {
      const own = parameters && `${parameters.get("uri")}\n${parameters.get("documentId")}\n`;
      quota = own === undefined ? bytes : bytes + [...committed.get("documents")!].reduce((sum, [key, value]) => (key.startsWith(own) ? sum : sum + (value as ArrayBuffer).byteLength), 0);
    },
    count: (parameters: URLSearchParams) => [...committed.get("documents")!.keys()].filter((key) => key.startsWith(`${parameters.get("uri")}\n${parameters.get("documentId")}\n`)).length,
  };
}

test("the kept copies of a document behave as the cases say", async () => {
  const store = standIn(), origin = "http://site.invalid";
  const scope: Record<string, any> = { fetch: () => Promise.reject(new Error("no network in this test")) };
  new Function("globalThis", "indexedDB", "location", readFileSync(join(import.meta.dirname, "routes.js"), "utf8"))(scope, store.indexedDB, new URL(origin));
  const local = (path: string, init?: RequestInit) => scope.fetch(new URL(path, origin).href, init);
  const { cases } = JSON.parse(readFileSync(join(import.meta.dirname, "routes-cases.json"), "utf8"));
  expect(await runRouteCases(cases, { fetch: local, count: async (parameters: URLSearchParams) => store.count(parameters), quota: store.quota })).toEqual([]);
}, 30000);
