import assert from "node:assert/strict";
import { test } from "bun:test";
import { JSDOM } from "jsdom";
import { renderEditorPageV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📄️pages/🟦️.ts";
import declaration from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🎥️shooting/🌐️site/🔣️.json" with { type: "json" };

assert.equal(declaration.version, 1);
const site = { ...declaration, version: 1 as const };

const shell = '<!doctype html><html><head><title>Shooting</title><meta name="description" content="Shooting"><script type="module" src="/editor.js"></script></head><body><div id="root"></div><img src="/logo.svg" alt=""></body></html>';

for (const locale of ["en", "de"] as const) {
  test(`Shooting startup exposes recovery in ${locale} when the editor module fails`, () => {
    const { window } = new JSDOM(renderEditorPageV1(shell, site, "shooting"), {
      url: "https://studio.example/",
      runScripts: "dangerously",
      beforeParse(window) {
        Object.defineProperty(window.navigator, "language", { value: locale });
        Object.defineProperty(window.navigator, "languages", { value: [locale] });
      },
    });
    try {
      const { document } = window;
      const loading = document.querySelector<HTMLElement>("[data-site-loading]")!;
      const recovery = document.querySelector<HTMLElement>("[data-site-startup-failure]")!;
      assert.equal(document.documentElement.lang, locale);
      assert.equal(recovery.hidden, true);
      assert.equal(loading.hidden, false);

      document.querySelector("img[src='/logo.svg']")!.dispatchEvent(new window.Event("error"));
      assert.equal(recovery.hidden, true);

      const script = document.querySelector("script[src='/editor.js']")!;
      const handoff = document.createElement("div");
      handoff.id = "semio-loader";
      document.body.append(handoff);
      script.dispatchEvent(new window.Event("error"));
      assert.equal(recovery.hidden, true);
      handoff.remove();

      script.dispatchEvent(new window.Event("error"));
      assert.equal(recovery.hidden, false);
      assert.equal(loading.hidden, true);
      assert.match(recovery.querySelector(`[role='alert'] [lang='${locale}']`)!.textContent!, /\S/u);
      assert.match(recovery.querySelector(`button [lang='${locale}']`)!.textContent!, /\S/u);
    } finally {
      window.close();
    }
  });
}
