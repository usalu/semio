import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import { bootProgressScript } from "../../../../../../../🧰️framework/🔨️modules/🚥️boot-progress/🟦️.ts";
import { readFileSync } from "node:fs";

const script = bootProgressScript(["webassembly", "jspi", "workers", "decompression", "secure-context"], "#ready", "[]");
const deployed = new JSDOM(readFileSync("/Users/ueli/Documents/cad.semio-tech.com/index.html", "utf8"));
const inline = [...deployed.window.document.querySelectorAll("script")].map(s => s.textContent).find(s => s.includes("semio-boot") && s.includes("Suspending"));
assert(inline, "Deployed inline boot script missing");
for (const [name, code] of [["authored", script], ["deployed", inline]]) {
  for (const missing of ["Suspending", "promising"]) {
    for (const locale of ["en", "de", "zz"]) {
      const dom = new JSDOM("<!doctype html><title>CAD</title><body><main id='root'></main>", { url: "https://cad.semio-tech.com/", runScripts: "outside-only" });
      const w = dom.window;
      Object.defineProperty(w.navigator, "languages", { value: [locale] });
      w.WebAssembly = { instantiate() {}, Suspending() {}, promising() {}, [missing]: undefined };
      w.Worker = function () {};
      w.DecompressionStream = function () {};
      w.HTMLCanvasElement.prototype.getContext = () => ({});
      Object.defineProperty(w.crypto, "subtle", { value: {} });
      w.eval(code);
      const alert = w.document.querySelector('[role="alert"]');
      assert(alert, name + " missing alert");
      if (name === "authored") assert.equal(w.document.documentElement.getAttribute("data-semio-browser-support"), "none");
      assert.equal(w.document.querySelector("#ready, progress"), null);
      assert.match(alert.textContent, /JSPI/i);
      if (locale === "zz") {
        assert.match(alert.textContent, /Chrome/);
        assert.match(alert.textContent, / · /);
      } else {
        assert.equal(alert.lang, locale);
      }
      console.log(name, missing, locale, "PASS");
      w.close();
    }
  }
}
deployed.window.close();
