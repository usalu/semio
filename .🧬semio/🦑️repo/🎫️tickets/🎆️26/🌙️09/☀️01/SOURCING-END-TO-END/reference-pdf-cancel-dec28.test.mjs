import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import ts from "typescript";
import cases from "./reference-pdf-cancel-dec28.json" with { type: "json" };
const file = "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖼️reference-media/🟦️.ts";
const tree = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
const fn = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "rasterizeReferencePdf"); assert.ok(fn);
const js = ts.transpile(fn.getText(tree), { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None });
const create = new Function("loadReferencePdfModule", "document", "REFERENCE_MEDIA_RASTER_MAX", js + "\nreturn rasterizeReferencePdf;");
for (const row of cases) test(row.name, async () => {
  const controller = new AbortController(); let destroyCount = 0, cancelCount = 0, rejectLoad, rejectRender;
  const loadingPromise = new Promise((resolve, reject) => { rejectLoad = reject; if (row.kind !== "loading") resolve({ numPages: 1, getPage: async () => ({ getViewport: ({ scale }) => ({ width: 400 * scale, height: 300 * scale }), render: () => ({ promise: new Promise((resolveRender, reject) => { rejectRender = reject; if (row.kind === "success") resolveRender(); }), cancel: () => { cancelCount++; rejectRender(new Error("cancelled")); } }) }) }); });
  const loader = { promise: loadingPromise, destroy: async () => { destroyCount++; if (row.kind === "loading") rejectLoad(new Error("destroyed")); } };
  const doc = { createElement: () => ({ width: 0, height: 0, getContext: () => ({}) }) };
  const raster = create(async () => ({ getDocument: () => loader }), doc, 4096);
  const result = raster("blob:pdf", 1, controller.signal);
  if (row.kind === "loading") { await Promise.resolve(); controller.abort(); await assert.rejects(result); }
  else if (row.kind === "rendering") { while (!rejectRender) await Promise.resolve(); controller.abort(); await assert.rejects(result); }
  else { const value = await result; assert.deepEqual([value.width, value.height], [400, 300]); }
  assert.equal(destroyCount, 1); assert.equal(cancelCount, row.kind === "rendering" ? 1 : 0);
});
