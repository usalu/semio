import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";
const source = readFileSync(new URL("./wfc-browser-local.ts", import.meta.url), "utf8");
const match = source.match(/export function ticketDiagnosticsHtml\(enabled: boolean\) \{([\s\S]*?)\n\}/u);
test("diagnostic opt-in seeds storage in head before application code", () => {
  expect(match).not.toBeNull();
  const code = new Bun.Transpiler({ loader: "ts" }).transformSync("function tags(enabled: boolean) {" + match![1] + "\n}\nreturn tags(enabled);");
  const tags = new Function("enabled", code);
  expect(tags(false)).toEqual([]);
  const [tag] = tags(true);
  expect(tag.tag).toBe("script");
  expect(tag.injectTo).toBe("head-prepend");
  const dom = new JSDOM(`<head><script>${tag.children}</script><script>window.guestDiagnostics = localStorage.getItem("SEMIO_RUNTIME_DIAGNOSTICS")</script></head>`, { url: "http://localhost/", runScripts: "dangerously" });
  expect((dom.window as any).guestDiagnostics).toBe("1");
  expect(source).toContain('ticketDiagnosticsHtml(process.env.WFC_BROWSER_DIAGNOSTICS === "1")');
});
