import { expect, test } from "bun:test";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { indexedDB } from "./🗑️generated/idb-test/node_modules/fake-indexeddb/build/esm/index.js";
import fixture from "./unreplayed-cross-document.fixture.json";

const schema = { type: "object", additionalProperties: false, required: ["user", "unrelatedDocument", "unreplayedDocument", "unreplayedId", "laterId", "unrelatedId", "en", "de"], properties: Object.fromEntries(Object.keys(fixture).map(key => [key, { type: "string", minLength: 1 }])) };
class TestChannel {
  static channels = new Set<TestChannel>();
  onmessage: ((event: { data: unknown }) => void) | null = null;
  constructor(readonly name: string) { TestChannel.channels.add(this); }
  postMessage(data: unknown) { for (const other of TestChannel.channels) if (other !== this && other.name === this.name) other.onmessage?.({ data: structuredClone(data) }); }
  close() { TestChannel.channels.delete(this); }
  unref() {}
}
Object.assign(globalThis, { indexedDB, BroadcastChannel: TestChannel });
const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "https://example.test/" });
for (const name of ["window", "document", "navigator", "HTMLElement", "Event", "DOMException", "MutationObserver"] as const) Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true });
Object.defineProperty(globalThis, "IS_REACT_ACT_ENVIRONMENT", { value: true, configurable: true });
const base = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules";
const { durableOutbox, OUTBOX_DATABASE_NAME, OUTBOX_STORE } = await import(`${base}/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts`);
const { beyondReplayV1, UNREPLAYED_CHANNEL_V1 } = await import(`${base}/🏪️store/🌐️browser-store/🧱️readable/🟦️.ts`);
const { createStorageLimitV1, storageLimitV1 } = await import(`${base}/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.ts`);
const { StorageLimitNoticeV1 } = await import(`${base}/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🟦️.tsx`);

const allRows = async () => {
  const db = await new Promise<IDBDatabase>((resolve, reject) => { const request = indexedDB.open(OUTBOX_DATABASE_NAME); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
  const rows = await new Promise<any[]>((resolve, reject) => { const request = db.transaction(OUTBOX_STORE).objectStore(OUTBOX_STORE).getAll(); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
  db.close(); return rows;
};

test("another document cannot acknowledge the failed replay of this one", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const outbox = durableOutbox({ factory: indexedDB });
  const abandoned = outbox.writer({ user: fixture.user, document: fixture.unreplayedDocument });
  const other = outbox.writer({ user: fixture.user, document: fixture.unrelatedDocument });
  abandoned.append([{ id: fixture.unreplayedId, dependencies: [], payload: {} }]);
  other.append([{ id: fixture.unrelatedId, dependencies: [], payload: {} }]);
  await Promise.all([abandoned.settled(), other.settled()]); await abandoned.close();
  const reopening = outbox.writer({ user: fixture.user, document: fixture.unreplayedDocument });
  const adopted = await reopening.adopt();
  expect(adopted).toHaveLength(1); expect(beyondReplayV1(adopted)).toBe(true);
  const scope = { user: fixture.user, document: fixture.unreplayedDocument, writer: reopening.writer, through: adopted[0]!.sequence! };
  const tabA = createStorageLimitV1(), tabB = createStorageLimitV1();
  const channel = new TestChannel(UNREPLAYED_CHANNEL_V1); channel.postMessage(scope); channel.close();
  expect(tabA.snapshot().lost).toBe(true); expect(tabB.snapshot().lost).toBe(true);
  reopening.append([{ id: fixture.laterId, dependencies: [], payload: {} }]); await reopening.settled();
  const before = (await allRows()).map(row => row.id).sort();
  await tabA.seen();
  const after = (await allRows()).map(row => row.id).sort();
  console.log(JSON.stringify({ notifiedScope: scope, before, after, unrelatedTabAcknowledged: true }));
  expect(after).toEqual(before);
  expect(tabA.snapshot().lost).toBe(false); expect(tabB.snapshot().lost).toBe(true);
  for (const locale of ["en", "de"] as const) {
    const channel = new TestChannel(UNREPLAYED_CHANNEL_V1); channel.postMessage(scope); channel.close();
    const node = document.createElement("div"); document.body.append(node); const root = createRoot(node);
    await act(async () => { root.render(React.createElement(StorageLimitNoticeV1, { locale }, React.createElement("span", null, "content"))); });
    expect(node.querySelector('[role="alertdialog"]')?.textContent).toContain(fixture[locale]);
    const button = node.querySelector('[data-semio-storage-limit-action="seen"]') as HTMLButtonElement;
    expect(button).toBeTruthy(); await act(async () => { button.click(); });
    expect(storageLimitV1.snapshot().lost).toBe(false); expect(node.querySelector('[role="alertdialog"]')).toBeNull();
    expect((await allRows()).map(row => row.id).sort()).toEqual(before);
    await act(async () => root.unmount()); node.remove();
  }
  await reopening.close();
  const future = outbox.writer({ user: fixture.user, document: fixture.unreplayedDocument });
  const restored = await future.adopt();
  expect(restored.map(row => row.id).sort()).toEqual([fixture.unreplayedId, fixture.laterId].sort());
  expect(beyondReplayV1(restored)).toBe(true);
  await Promise.all([future.close(), other.close()]);
});
