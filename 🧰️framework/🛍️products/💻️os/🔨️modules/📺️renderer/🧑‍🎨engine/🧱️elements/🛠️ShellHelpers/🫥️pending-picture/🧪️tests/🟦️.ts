/** 🫥️ The life of a pending picture, from the shared rows, and the sizes read from real PNG and JPEG files against sharp. */
import sharp from "sharp";
import { expect, test } from "vitest";
import law from "./🔣️.json" with { type: "json" };
import { createPendingPicturesV1 } from "../🟦️.ts";
import { statedPictureSizeV1 } from "../../📐️picture-limit/📄️header/🟦️.ts";

for (const row of law.cases) test(row.name, () => {
  const pictures = createPendingPicturesV1(), cancelled: string[] = [], retired = new Set<string>(), handles = new Map<string, { id: number; drop: () => void }>();
  for (const [step, key, expected] of row.steps as [string, string, string[]?][]) {
    if (step === "begin") handles.set(key, pictures.begin({ owner: "c", name: key, width: 2364, height: 1773, image: null, current: () => !retired.has(key), cancel: () => cancelled.push(key) }));
    else if (step === "see") pictures.see("c", key);
    else if (step === "drop" || step === "finish") handles.get(key)!.drop();
    else if (step === "retire") retired.add(key);
    else if (step === "cancel") pictures.shown("c", "d1").find((picture) => picture.name === key)!.cancel();
    else expect(pictures.shown("c", key).map((picture) => picture.name)).toEqual(expected);
  }
  expect(cancelled).toEqual((row as { cancelled?: string[] }).cancelled ?? []);
});

test("reads the stated size of a 4000x3000 PNG and JPEG as sharp does", async () => {
  const source = sharp({ create: { width: 4000, height: 3000, channels: 3, background: "#336699" } });
  for (const bytes of [await source.clone().png().toBuffer(), await source.clone().jpeg().toBuffer()]) {
    const { width, height } = await sharp(bytes).metadata();
    expect(statedPictureSizeV1(new Uint8Array(bytes))).toEqual({ width, height });
  }
});

test("a transfer share only grows, ends at one and is redrawn at most ten times a second", () => {
  const pictures = createPendingPicturesV1();
  let drawn = 0;
  const handle = pictures.begin({ owner: "c", name: "a", width: 1, height: 1, image: null, current: () => true, cancel: () => {} });
  pictures.see("c", "d1");
  pictures.subscribe("c", () => { drawn += 1; });
  for (let chunk = 1; chunk < 1000; chunk += 1) handle.sent(chunk / 1000);
  expect(drawn).toBe(1);
  handle.sent(0.1);
  expect(pictures.shown("c", "d1")[0]!.sent).toBe(0.999);
  handle.sent(1);
  expect(drawn).toBe(2);
});

