import { test, expect } from "bun:test";
import { JSDOM } from "jsdom";
const dom = new JSDOM("<!doctype html><body><main id=one><button id=a></button><section id=nested><button id=b></button></section></main><main id=two><button id=c></button></main><button id=outside></button></body>");
Object.assign(globalThis, { window: dom.window, document: dom.window.document, Node: dom.window.Node, HTMLElement: dom.window.HTMLElement, Element: dom.window.Element });
const api = await import("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx");
test("shell owns its controls, nearest nested shell, and active global target", async () => {
  const one = document.getElementById("one")!, two = document.getElementById("two")!, nested = document.getElementById("nested")!;
  const off1 = api.registerShellActivityRoot(one), off2 = api.registerShellActivityRoot(two), off3 = api.registerShellActivityRoot(nested);
  try {
    const cases = (await import("./shell-input-ownership.json")).default;
    for (const row of cases) expect(api.shellOwnsInputV1(document.getElementById(row.root), row.target === "body" ? document.body : document.getElementById(row.target)!)).toBe(row.owned);
    expect(api.shellOwnsInputV1(null, document.body)).toBe(false);
  } finally { off3(); off2(); off1(); }
});
