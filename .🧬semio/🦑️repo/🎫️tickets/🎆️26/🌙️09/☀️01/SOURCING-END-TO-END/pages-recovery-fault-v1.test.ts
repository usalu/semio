import { afterEach, expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./pages-recovery-fault-v1.json";
import { exerciseRecoveryV1, installRecoveryReadFaultV1 } from "./pages-recovery.mjs";
import { assertReleaseBrowserEvidence } from "./stage-pages.mjs";

const originalStore = Object.getOwnPropertyDescriptor(globalThis, "IDBObjectStore");
const originalStorage = Object.getOwnPropertyDescriptor(globalThis, "sessionStorage");
afterEach(() => {
  if (originalStore) Object.defineProperty(globalThis, "IDBObjectStore", originalStore); else Reflect.deleteProperty(globalThis, "IDBObjectStore");
  if (originalStorage) Object.defineProperty(globalThis, "sessionStorage", originalStorage); else Reflect.deleteProperty(globalThis, "sessionStorage");
});

test("one-shot recovery fault targets only the original stored checkpoint", () => {
  const schema = { type: "object", required: ["database", "documentId", "revision", "cases"], properties: { database: { type: "string", minLength: 1 }, documentId: { type: "string", minLength: 1 }, revision: { type: "integer", minimum: 1 }, cases: { type: "array", minItems: 5 } } };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const memory = new Map<string, string>();
  const storage = { getItem: (key: string) => memory.get(key) ?? null, setItem: (key: string, value: string) => { memory.set(key, value); } };
  class Store { constructor(readonly name: string, readonly transaction: { db: { name: string }; mode: string }) {} get(key: unknown) { return key; } }
  Object.defineProperty(globalThis, "IDBObjectStore", { configurable: true, value: Store });
  Object.defineProperty(globalThis, "sessionStorage", { configurable: true, value: storage });
  const marker = "fixture-fault";
  storage.setItem(marker, JSON.stringify({ database: fixture.database, id: fixture.documentId, revision: fixture.revision, fired: false }));
  installRecoveryReadFaultV1(marker);
  for (const row of fixture.cases) {
    const source = new Store(row.store, { db: { name: row.database }, mode: row.mode });
    if (row.fault) expect(() => source.get(row.key)).toThrow("diagnostic checkpoint read");
    else expect(source.get(row.key)).toEqual(row.key);
  }
  expect(JSON.parse(storage.getItem(marker)!).fired).toBe(true);
  const source = new Store("checkpoints", { db: { name: fixture.database }, mode: "readonly" });
  expect(source.get([fixture.documentId, fixture.revision])).toEqual([fixture.documentId, fixture.revision]);
});


test("diagnostic evidence cannot serve as a strict release receipt", () => {
  const diagnostic = { site: "0123456789abcdef", recovery: [{ locale: "en-US", fault: "checkpoint-read", recoveryAlert: true, retry: true, checkpointUnchanged: true }] };
  expect(() => assertReleaseBrowserEvidence(diagnostic)).toThrow();
});


test("recovery diagnostic requires the fired fault and the same checkpoint after retry", async () => {
  const original = { id: fixture.documentId, revision: fixture.revision, sha256: "a".repeat(64) };
  function pageModel({ fired = true, changed = false } = {}) {
    let target: any, proofReads = 0, retries = 0;
    const alert = { waitFor: async () => {}, isVisible: async () => false, getByRole: () => ({ click: async () => { retries++; } }) };
    const page = {
      addInitScript: async () => {}, goto: async () => {}, reload: async () => {}, waitForNavigation: async () => {},
      getByRole: (role: string) => role === "alert" ? { filter: () => ({ first: () => alert }) } : { locator: () => ({ first: () => ({ waitFor: async () => {} }) }) },
      waitForFunction: async () => ({ jsonValue: async () => ++proofReads === 1 || !changed ? original : { ...original, revision: original.revision + 1 }, dispose: async () => {} }),
      evaluate: async (_fn: unknown, argument: any) => {
        if (typeof argument === "string") return { ...target, fired };
        if (argument?.original) { target = { database: argument.database, id: argument.original.id, revision: argument.original.revision }; return; }
        return original;
      },
    };
    return { page, retries: () => retries };
  }
  const labels = { locale: "en-US", pool: "Pool" };
  const success = pageModel();
  expect(await exerciseRecoveryV1(success.page, "https://example.test/", labels)).toEqual({ locale: "en-US", fault: "checkpoint-read", recoveryAlert: true, retry: true, checkpointUnchanged: true });
  expect(success.retries()).toBe(1);
  await expect(exerciseRecoveryV1(pageModel({ fired: false }).page, "https://example.test/", labels)).rejects.toThrow("Only the selected checkpoint read may fail");
  await expect(exerciseRecoveryV1(pageModel({ changed: true }).page, "https://example.test/", labels)).rejects.toThrow("Retry must reopen the exact unchanged document checkpoint");
});
