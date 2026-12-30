import { expect, test } from "bun:test";
import Ajv from "ajv";
import { EncodeJob } from "../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import { imageReferenceLines } from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts";
import type { BrowserBlobStore } from "../../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { withBrowserCustodyV1, browserCustodyHolderV1 } from "../../🔒️custody/🟦️.ts";
import { keepBrowserImagesV1 } from "../🟦️.ts";
import cases from "./cases.json" with { type: "json" };

const locks = { request: async (name: string, _options: unknown, run: (lock: unknown) => Promise<unknown>) => run({ name, mode: "exclusive" }) } as unknown as Pick<LockManager, "request">;
const job = new EncodeJob(513, 1);
const tiles = new Map<string, Uint8Array>();
job.step(new Uint8Array(513 * 4).map((_, index) => index % 251), tiles, Number.MAX_SAFE_INTEGER);
const reference = job.result!;
const lines = imageReferenceLines([reference]);
const leaf = [...tiles.keys()].find((key) => key !== reference.root)!;
const unique = new Ajv().compile({ type: "array", items: { type: "string" }, uniqueItems: true, minItems: 2 });

test.each(cases)("$id", async ({ damage, expected }) => {
  const announced: (readonly string[])[] = [];
  const held: { holder: string; hashes: readonly string[]; sourceHolder?: string }[] = [];
  const pinned: { holder: string; hash: string }[] = [];
  const control = new AbortController();
  const blobs: Pick<BrowserBlobStore, "get" | "pin" | "hold"> = {
    get: async (hash) => {
      if (damage === "cancel") control.abort();
      const bytes = hash === leaf && damage === "missing" ? undefined : hash === leaf && damage === "corrupt" ? Uint8Array.of(0) : tiles.get(hash);
      return bytes === undefined ? undefined : { hash, bytes, mediaType: "application/octet-stream", encoding: "raw", pinned: false };
    },
    pin: async (holder, records, options) => {
      options?.signal?.throwIfAborted();
      pinned.push(...records.map(({ hash }) => ({ holder, hash })));
      if (damage === "pin") throw new Error("pin.failed");
      if (damage === "cancel-pin") control.abort();
    },
    hold: async (holder, hashes, options) => {
      held.push({ holder, hashes, sourceHolder: options?.sourceHolder });
      return damage === "hold" ? [leaf] : [];
    },
  };
  const task = withBrowserCustodyV1(locks, "drawing", (permit) => keepBrowserImagesV1(blobs, "drawing", damage === "line" ? [...lines, "not a reference"] : [...lines, ...lines], control.signal, (hashes) => { announced.push(hashes); }, damage === "hold" ? { holder: "restore", hashes: new Set(tiles.keys()) } : undefined, undefined, {generation:1,permit}));
  if (expected !== "kept") {
    if (expected === "cancel") await expect(task).rejects.toBeInstanceOf(DOMException);
    else await expect(task).rejects.toThrow(expected);
    expect(announced).toEqual([]);
    expect(held).toEqual(damage === "hold" ? [{ holder: browserCustodyHolderV1("drawing",1), hashes: [...tiles.keys()].sort(), sourceHolder: "restore" }] : []);
    expect(pinned.length).toBe(damage === "pin" || damage === "cancel-pin" ? 1 : 0);
    return;
  }
  const hashes = await task;
  expect(unique(hashes)).toBe(true);
  expect(hashes.toSorted()).toEqual([...tiles.keys()].toSorted());
  expect(pinned).toEqual(hashes.map(hash => ({ holder: browserCustodyHolderV1("drawing",1), hash })));
  expect(held).toEqual([]);
  expect(announced).toEqual([hashes]);
});
