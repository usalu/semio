import { expect, mock, test } from "bun:test";
import type { Browser, Locator, Page } from "playwright";

let current = "example", revision = 0, offline = false, pages = 0;
const events: string[] = [];
const receiptRoots: string[][] = [];
mock.module("./🧪️browser-saved-document.ts", () => ({ savedDocumentReceipt: async (_page: Page, hashes: string[]) => { receiptRoots.push([...hashes]); return { id: current, revision }; } }));
const { verifyBrepOffline } = await import("./🧪️browser-raw-brep-offline.ts");

const root = "a".repeat(64);
test.each([
  { id: "inline", url: "data:fixture" },
  { id: "retained", url: "semio-blob:" + root + ":862824b", root },
])("BRep proof saves $id and exports from the fresh offline page", async placement => {
  current = "example"; revision = 0; offline = false; pages = 0; events.length = 0; receiptRoots.length = 0;
  const locator = {
    locator(selector: string) {
      if (selector.includes('data-semio-action="create"')) return { click: async () => { current = `blank${++revision}`; events.push("create"); } };
      if (selector.includes('data-semio-document-id=')) return { locator: () => ({ click: async () => { expect(offline).toBe(true); current = "blank1"; revision = 2; events.push("reopen"); } }) };
      if (selector.includes('aria-current="true"')) return { waitFor: async () => {}, locator: () => ({ getAttribute: async () => current }) };
      return this;
    },
    first() { return this; },
    waitFor: async () => {},
    evaluate: async (_fn: unknown, id?: string) => id ? false : ({ instances: [], meshes: [] }),
  };
  const page = {
    on: () => {}, locator: () => locator,
    evaluate: async () => current,
    waitForFunction: async () => {},
    close: async () => { events.push("close"); },
  };
  const context = {
    newPage: async () => { pages++; events.push(`page${pages}`); return page; },
    setOffline: async (value: boolean) => { offline = value; events.push("offline"); },
    close: async () => {},
  };
  const browser = { newContext: async () => context } as unknown as Browser;
  const world = locator as unknown as Locator;
  await verifyBrepOffline(browser, "world", async () => world, async () => world,
    async () => { revision++; events.push("pick"); return placement; },
    async (_page: Page, _world, selected) => {
      expect(selected).toEqual(placement);
      events.push(offline ? "export-offline" : "export-online");
    });
  const expected = placement.root ? [placement.root] : [];
  expect(receiptRoots).toEqual([[], expected, [], [], expected]);
  expect(events).toEqual(["page1", "create", "pick", "export-online", "create", "close", "page2", "offline", "reopen", "export-offline"]);
});
