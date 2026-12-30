import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createElement } from "react";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { renderToStaticMarkup } from "react-dom/server";
import { JSDOM } from "jsdom";

const [interpreter, editor, scratch] = process.argv.slice(2);
const shell = readFileSync(interpreter + "/♿️surface-shell/🟦️.tsx", "utf8");
const accessibility = readFileSync(interpreter + "/📐️layout-accessibility/🟦️.tsx", "utf8");
mkdirSync(scratch, { recursive: true });
const module = resolve(scratch, "original-export-surface.tsx");
writeFileSync(module, [
  `import React, { useLayoutEffect, useRef, useState, createContext } from "react";`,
  `const sharedBorderlessBoxProps = {}; const dispatchTrigger = () => {}; const surfaceContentLayout = () => undefined; const SurfaceNameContext = createContext(undefined);`,
  shell.slice(shell.indexOf("const SURFACE_DRAWING_KINDS")),
  accessibility.slice(accessibility.indexOf("export function accessibilityAriaProps"), accessibility.indexOf("//#endregion Accessibility")),
].join("\n"));
const { SurfaceAccessibilityShell } = await import(pathToFileURL(module).href);
const fixture = JSON.parse(readFileSync(editor + "/📤️export-tool-job/🧵️retained/report-publications.json", "utf8"));
assert.deepEqual(fixture.windows.filter(({ kind }) => /^layout-(blueprint|preview)$/u.test(kind)), fixture.expected);
for (const locale of ["en", "de"]) {
  for (const window of fixture.expected) {
    for (const loss of [true, false]) {
      const description = loss ? fixture.report[locale].join(" ") : undefined;
      const label = window.kind === "layout-preview" ? "Preview" : "Blueprint";
      const record = { id: window.id, key: window.id, component: { type: "surface", kind: "canvas-2d" }, accessibility: { label, description } };
      const markup = renderToStaticMarkup(createElement(SurfaceAccessibilityShell, { record, context: {}, children: createElement("canvas") }));
      const { window: { document } } = new JSDOM(markup);
      const canvas = document.querySelector('[data-ui-surface-shell][role="application"]');
      assert.ok(canvas?.querySelector("canvas"));
      assert.equal(canvas.getAttribute("aria-label"), label);
      const id = canvas.getAttribute("aria-describedby");
      assert.equal(id === null ? undefined : document.getElementById(id)?.textContent, description);
    }
  }
}
console.log("Passed 12 browser DOM warning and clean-export cases in both locales");
