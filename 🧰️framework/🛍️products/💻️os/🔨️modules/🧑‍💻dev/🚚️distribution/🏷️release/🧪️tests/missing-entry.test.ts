import assert from "node:assert/strict";
import { test } from "node:test";
import { JSDOM } from "jsdom";
import { releasePageV1, releaseSiteV1 } from "../🟦️.ts";
import fixture from "./missing-entry.json" with { type: "json" };

const rendered = releasePageV1(fixture.html, fixture.module, releaseSiteV1("draw")).html;

for (const row of fixture.scenarios) test(`an entry load failure has an accessible recovery for ${row.locale}`, () => {
  const { window } = new JSDOM(rendered, {
    url: "https://draw.example/deep/path",
    runScripts: "dangerously",
    beforeParse(view) {
      Object.defineProperty(view.navigator,"languages",{value:[row.locale]});
    },
  });
  const { document } = window;
  try {
    document.querySelector("link")!.dispatchEvent(new window.Event("error"));
    assert.equal(document.querySelector("[data-semio-entry-failed]"), null);
    document.querySelector('script[type="module"]')!.dispatchEvent(new window.Event("error"));
    const recovery = document.querySelector("[data-semio-entry-failed]");
    assert.equal(recovery?.querySelector('[role="alert"]')?.textContent,row.message);
    const reload = recovery?.querySelector("button");
    assert.equal(reload?.textContent,row.reload);
    assert.equal(reload?.type,"button");
    assert.equal(window.location.pathname,"/deep/path");
  } finally { window.close(); }
});

test("successful entry delivery clears the startup error listener", () => {
  const { window } = new JSDOM(rendered,{runScripts:"dangerously"});
  try {
    const script = window.document.querySelector('script[type="module"]')!;
    script.dispatchEvent(new window.Event("load"));
    script.dispatchEvent(new window.Event("error"));
    assert.equal(window.document.querySelector("[data-semio-entry-failed]"),null);
  } finally { window.close(); }
});
