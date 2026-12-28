import { expect, test } from "bun:test";
import { installStorageFallbackV1 } from "../🟦️.ts";

const refusing = () => Object.defineProperties({}, {
  localStorage: { configurable: true, get: () => { throw new DOMException("denied", "SecurityError"); } },
  sessionStorage: { configurable: true, get: () => { throw new DOMException("denied", "SecurityError"); } },
}) as { localStorage: Storage; sessionStorage: Storage };

test("blocked getters become memory storage for this visit", () => {
  const host = refusing();
  expect(installStorageFallbackV1(host)).toBe(true);
  host.localStorage.setItem("language", "de");
  expect([host.localStorage.getItem("language"), host.localStorage.length, host.sessionStorage.getItem("language")]).toEqual(["de", 1, null]);
  host.localStorage.removeItem("language");
  expect(host.localStorage.length).toBe(0);
});

test("a browser that allows storage is left alone", () => {
  const own = { length: 0 };
  const host = { localStorage: own, sessionStorage: own };
  expect([installStorageFallbackV1(host), host.localStorage === own]).toEqual([false, true]);
});
