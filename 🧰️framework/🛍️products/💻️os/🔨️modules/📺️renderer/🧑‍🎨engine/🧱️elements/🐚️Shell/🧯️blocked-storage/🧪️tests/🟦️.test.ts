import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./cases.json" with { type: "json" };
import { installStorageFallbackV1 } from "../🟦️.ts";

test.each(cases)("$id", ({ url, blocked }) => {
  const page = new JSDOM("", { url });
  try {
    const { window } = page;
    const stores = ["localStorage", "sessionStorage"] as const;
    for (const storage of stores) {
      const obtain = () => window[storage];
      if (blocked) expect(obtain).toThrow("opaque origins");
      else obtain().setItem("existing", "retained");
    }
    const original = Object.getOwnPropertyDescriptor(window, "localStorage")?.get;
    installStorageFallbackV1(window);
    installStorageFallbackV1(window);
    const { localStorage, sessionStorage } = window;
    if (!blocked) expect(Object.getOwnPropertyDescriptor(window, "localStorage")?.get).toBe(original);
    expect(localStorage.getItem("existing")).toBe(blocked ? null : "retained");
    localStorage.setItem("document", "one");
    sessionStorage.setItem("document", "two");
    expect([localStorage.getItem("document"), sessionStorage.getItem("document")]).toEqual(["one", "two"]);
    localStorage.clear();
    localStorage.setItem("a", "1");
    localStorage.setItem("b", "2");
    localStorage.setItem("a", "3");
    expect([localStorage.length, localStorage.key(0), localStorage.key(1), localStorage.key(2)]).toEqual([2, "a", "b", null]);
    localStorage.removeItem("a");
    expect([localStorage.getItem("a"), localStorage.getItem("b"), sessionStorage.getItem("document")]).toEqual([null, "2", "two"]);
  } finally { page.window.close(); }
});
