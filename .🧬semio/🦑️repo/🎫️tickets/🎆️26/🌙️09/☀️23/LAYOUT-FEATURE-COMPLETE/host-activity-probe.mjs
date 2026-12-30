import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";

const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⏳️HostActivity/🟦️.tsx");
const { HostActivity } = await import(root);
const rows = JSON.parse(await readFile(new URL("./host-activity.json", import.meta.url), "utf8"));
for (const { props, expected } of rows) {
  const { window } = new JSDOM(renderToStaticMarkup(createElement(HostActivity, {
    ...props,
    action: props.action && { ...props.action, run: () => undefined },
  })));
  const doc = window.document;
  try {
    assert.equal(doc.querySelector("[role]")?.getAttribute("role"), expected.role);
    for (const word of [props.message, props.detail].filter(Boolean)) assert.ok(doc.body.textContent.includes(word));
    const progress = doc.querySelector("progress");
    assert.equal(progress?.getAttribute("aria-label") ?? null, expected.progress);
    assert.equal(progress?.getAttribute("value") ?? null, expected.value);
    assert.equal(doc.querySelector("button")?.textContent ?? null, expected.action);
    if (expected.action) assert.equal(doc.querySelector("button").type, "button");
  } finally { window.close(); }
}
console.log(`${rows.length} accessible host activity cases verified through React and jsdom`);
