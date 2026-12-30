import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
const requireFixture = createRequire(fileURLToPath(new URL("./🗑️generated/offline-api-deps/package.json", import.meta.url)));
export const { IDBFactory } = requireFixture("fake-indexeddb");
export class FakeCache {
  entries = new Map();
  async put(key, response) { this.entries.set(String(key), response.clone()); }
  async match(key) { return this.entries.get(String(key))?.clone(); }
  async delete(key) { return this.entries.delete(String(key)); }
}
export class FakeCaches {
  entries = new Map();
  async open(name) { if (!this.entries.has(name)) this.entries.set(name, new FakeCache()); return this.entries.get(name); }
  async keys() { return [...this.entries.keys()]; }
  async delete(name) { return this.entries.delete(name); }
}
export class FakeLocks {
  tail = Promise.resolve();
  async request(_name, options, action) {
    if (options.signal?.aborted) throw new Error("lock aborted");
    const prior = this.tail; let release; this.tail = new Promise(resolve => { release = resolve; });
    await prior;
    try { if (options.signal?.aborted) throw new Error("lock aborted"); return await action(); }
    finally { release(); }
  }
}
