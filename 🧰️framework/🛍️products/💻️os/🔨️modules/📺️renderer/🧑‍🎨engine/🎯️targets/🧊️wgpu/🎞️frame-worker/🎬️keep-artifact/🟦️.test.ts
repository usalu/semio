import { expect, test, vi } from "vitest";
import { createWgpuPlaybackKeepV1 } from "./🟦️.ts";

test("keep remains unavailable without an authorized browser folder and exact owners", async () => {
  vi.stubGlobal("indexedDB", {});
  vi.stubGlobal("navigator", { locks: {} });
  let response = "null";
  const keep = createWgpuPlaybackKeepV1(new Map(), async () => response);
  expect(await keep.refresh(new AbortController().signal)).toBe(false);
  expect(keep.available({ pluginId: "missing" } as never)).toBe(false);
  response = JSON.stringify("/@browser/local");
  expect(await keep.refresh(new AbortController().signal)).toBe(true);
  expect(keep.available({ pluginId: "missing" } as never)).toBe(false);
  response = JSON.stringify("/native/path");
  expect(await keep.refresh(new AbortController().signal)).toBe(false);
  vi.unstubAllGlobals();
});
