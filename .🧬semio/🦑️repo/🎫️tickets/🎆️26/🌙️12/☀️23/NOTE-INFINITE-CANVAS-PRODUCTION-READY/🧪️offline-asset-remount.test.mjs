import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { closeOfflineOriginV1, diagnosticWav } from "./🐍️offline-asset-remount.mjs";

test("offline asset journey uses a bounded generated PCM fixture and stays unregistered", () => {
  const wav = diagnosticWav();
  expect(wav.toString("ascii", 0, 4)).toBe("RIFF");
  expect(wav.toString("ascii", 8, 12)).toBe("WAVE");
  expect(wav.readUInt32LE(4)).toBe(wav.length - 8);
  expect(wav.readUInt16LE(20)).toBe(1);
  expect(wav.readUInt16LE(22)).toBe(1);
  expect(wav.readUInt32LE(24)).toBe(8000);
  expect(wav.readUInt16LE(34)).toBe(8);
  expect(wav.readUInt32LE(40)).toBe(wav.length - 44);
  expect(wav.readUInt32LE(40) / wav.readUInt32LE(24)).toBe(2);
  const source = readFileSync(new URL("./🐍️offline-asset-remount.mjs", import.meta.url), "utf8");
  expect(source).not.toContain("addInitScript");
  expect(source).not.toContain("prototype.");
  for (const name of ["🐍️journeys.mjs", "📦️site-evidence.mjs"]) expect(readFileSync(new URL(name, import.meta.url), "utf8")).not.toContain("offline-asset-remount");
});


test("offline remount closes the sole origin and refuses other live pages", async () => {
  let closed = false;
  const page = { isClosed: () => closed, close: async () => { closed = true; } };
  const context = { pages: () => closed ? [] : [page] };
  await closeOfflineOriginV1(page, context);
  expect(closed).toBe(true);
  const another = { isClosed: () => false, close: async () => { throw Error("must not close"); } };
  await expect(closeOfflineOriginV1(another, { pages: () => [another, page] })).rejects.toThrow("only live page");
  const stuck = { isClosed: () => false, close: async () => {} };
  await expect(closeOfflineOriginV1(stuck, { pages: () => [stuck] })).rejects.toThrow("did not close");
});
