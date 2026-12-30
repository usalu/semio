import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import test from "node:test";
import * as THREE from "three";
import cases from "./reference-media-cancel-dec28.json" with { type: "json" };
const { referenceMediaPort } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖼️reference-media/🟦️.ts")));
for (const row of cases) test(row.name, async () => {
  const original = globalThis.Image, originalDocument = globalThis.document; const instances = [];
  class ImageMock {
    constructor() { instances.push(this); this.naturalWidth = row.width ?? 0; this.naturalHeight = row.height ?? 0; this.onload = null; this.onerror = null; this._src = ""; }
    set src(value) { if (row.kind === "sync" && value) throw new Error("source refused"); this._src = value; if (row.kind === "sync-load" && value) this.onload(new Event("load")); }
    get src() { return this._src; }
    removeAttribute(name) { if (name === "src") this._src = ""; }
  }
  globalThis.Image = ImageMock;
  globalThis.document = { createElement: () => ({ width: 0, height: 0, getContext: () => ({ drawImage() {} }) }) };
  try {
    const controller = new AbortController(); let listeners = 0;
    const add = controller.signal.addEventListener.bind(controller.signal), remove = controller.signal.removeEventListener.bind(controller.signal);
    controller.signal.addEventListener = (...args) => { if (args[0] === "abort") listeners++; return add(...args); };
    controller.signal.removeEventListener = (...args) => { if (args[0] === "abort") listeners--; return remove(...args); };
    if (row.kind === "pre") controller.abort();
    const run = referenceMediaPort.loadReferenceTexture({ url: "blob:test", mediaKind: row.svg ? "svg" : "image" }, controller.signal);
    if (row.kind === "pre") { await assert.rejects(run); assert.equal(instances.length, 0); }
    else if (row.kind === "sync") await assert.rejects(run, /source refused/u);
    else {
      const image = instances[0]; assert.ok(image); assert.equal(image.crossOrigin, "anonymous");
      if (row.kind === "cancel") { controller.abort(); await assert.rejects(run); assert.equal(image.src, ""); }
      else if (row.kind === "error") { image.onerror(new Event("error")); await assert.rejects(run); }
      else {
        if (row.kind !== "sync-load") image.onload(new Event("load")); const result = await run;
        assert.deepEqual([result.width, result.height], [row.width, row.height]);
        assert.ok(result.texture instanceof THREE.Texture);
        if (row.svg) { assert.ok(result.texture instanceof THREE.CanvasTexture); assert.equal(result.texture.colorSpace, THREE.SRGBColorSpace); }
        else { assert.equal(result.texture.image, image); assert.equal(result.texture.colorSpace, THREE.NoColorSpace); } assert.equal(result.texture.flipY, true);
        assert.ok(result.texture.version > 0); result.texture.dispose();
      }
    }
    assert.equal(listeners, 0);
    if (instances[0]) { assert.equal(instances[0].onload, null); assert.equal(instances[0].onerror, null); }
  } finally { globalThis.Image = original; globalThis.document = originalDocument; }
});
