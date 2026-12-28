import { expect, test } from "bun:test";
import { z } from "zod";
import { observeBrowserDocumentNameV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🏷️name/🟦️.ts";
import type { BrowserStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import input from "./🔣️browser-document-name.json" with { type: "json" };

const fixture = z.object({
  key: z.string().min(1), otherKey: z.string().min(1), older: z.string(), newer: z.string(), expected: z.array(z.string()), documentRevision: z.number().int().positive(),
}).parse(input);

test("only the newest name read for the active document reaches the title", async () => {
  type Row = Readonly<{ id: string; name: string }>;
  const reads: ((rows: readonly Row[]) => void)[] = [];
  let listener: ((change: Readonly<{ id: string; revision: number | null }>) => void) | undefined;
  let unsubscribed = false;
  const seen: (string | undefined)[] = [];
  const stop = observeBrowserDocumentNameV1(fixture.key, async () => ({
    list: () => new Promise<readonly Row[]>(resolve => reads.push(resolve)),
    subscribe: change => { listener = change; return () => { unsubscribed = true; }; },
  }), name => seen.push(name));

  await Promise.resolve();
  listener?.({ id: fixture.otherKey, revision: null });
  listener?.({ id: fixture.key, revision: fixture.documentRevision });
  expect(reads).toHaveLength(1);
  listener?.({ id: fixture.key, revision: null });
  expect(reads).toHaveLength(2);
  reads[1]!([{ id: fixture.key, name: fixture.newer }]);
  await Promise.resolve();
  reads[0]!([{ id: fixture.key, name: fixture.older }]);
  await Promise.resolve();
  expect(seen).toEqual(fixture.expected);

  listener?.({ id: fixture.key, revision: null });
  stop();
  reads[2]!([]);
  await Promise.resolve();
  expect(unsubscribed).toBeTrue();
  expect(seen).toEqual(fixture.expected);
});


test("the browser library publishes local document renames to the title", async () => {
  let name = fixture.older;
  const store = {
    list: async () => [{ id: fixture.key, name, schema: "", createdAt: 0, changedAt: 0, deleted: false }],
    rename: async (_id: string, value: string) => { name = value; },
    subscribe: () => () => undefined,
  } satisfies Pick<BrowserStoreV1, "list" | "rename" | "subscribe">;
  const blobs = { get: async () => undefined, pin: async () => undefined, hold: async () => undefined, acknowledge: async () => undefined };
  const library = browserLibraryV1(store as BrowserStoreV1, blobs);
  const seen: (string | undefined)[] = [];
  const stop = observeBrowserDocumentNameV1(fixture.key, async () => library, value => seen.push(value));
  await Promise.resolve();
  await Promise.resolve();
  await library.rename(fixture.key, fixture.newer);
  expect(seen).toEqual([fixture.older, fixture.newer]);
  stop();
});
