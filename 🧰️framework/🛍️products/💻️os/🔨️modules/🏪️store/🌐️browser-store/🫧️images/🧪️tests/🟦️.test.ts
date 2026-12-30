import { expect, test } from "bun:test";
import Ajv from "ajv";
import { EncodeJob } from "../../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import { imageReferenceLines } from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts";
import { keepBrowserImagesV1, type BrowserImageCustodyV1 } from "../🟦️.ts";
import cases from "./cases.json" with { type: "json" };

const job = new EncodeJob(513, 1);
const tiles = new Map<string, Uint8Array>();
job.step(new Uint8Array(513 * 4).map((_, index) => index % 251), tiles, Number.MAX_SAFE_INTEGER);
const reference = job.result!;
const lines = imageReferenceLines([reference]);
const leaf = [...tiles.keys()].find((key) => key !== reference.root)!;
const unique = new Ajv().compile({ type: "array", items: { type: "string" }, uniqueItems: true, minItems: 2 });

test.each(cases)("$id", async ({ damage, expected }) => {
  const announced: (readonly string[])[] = [];
  const held: { holder: string; hashes: readonly string[] }[] = [];
  const control = new AbortController();
  const blobs: BrowserImageCustodyV1 = {
    get: async (hash) => {
      if (damage === "cancel") control.abort();
      const bytes = hash === leaf && damage === "missing" ? undefined : hash === leaf && damage === "corrupt" ? Uint8Array.of(0) : tiles.get(hash);
      return bytes === undefined ? undefined : { bytes };
    },
    hold: async (holder, hashes) => {
      held.push({ holder, hashes });
      return damage === "hold" ? [leaf] : [];
    },
  };
  const task = keepBrowserImagesV1(blobs, "drawing", damage === "line" ? [...lines, "not a reference"] : [...lines, ...lines], control.signal, (hashes) => { announced.push(hashes); });
  if (expected !== "kept") {
    if (expected === "cancel") await expect(task).rejects.toBeInstanceOf(DOMException);
    else await expect(task).rejects.toThrow(expected);
    expect(announced).toEqual([]);
    expect(held.length).toBe(damage === "hold" ? 1 : 0);
    return;
  }
  const hashes = await task;
  expect(unique(hashes)).toBe(true);
  expect(hashes.toSorted()).toEqual([...tiles.keys()].toSorted());
  expect(held).toEqual([{ holder: "browser-document:drawing", hashes }]);
  expect(announced).toEqual([hashes]);
});
