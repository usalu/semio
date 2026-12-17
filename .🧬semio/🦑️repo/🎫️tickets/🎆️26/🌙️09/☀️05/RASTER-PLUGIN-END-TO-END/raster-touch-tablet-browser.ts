import assert from "node:assert/strict";
import { plugin } from "bun";
import { dirname, join } from "node:path";

const target = join(import.meta.dir, "raster-touch-capture-browser.ts");
const base = await Bun.file(target).text();
const anchor = "once('locale: \"en-US\", acceptDownloads: true', 'locale: \"en-US\", hasTouch: true, acceptDownloads: true');";
const tablet = "once('width: 1600, height: 1050', 'width: 1024, height: 768');";
assert.equal(base.split(anchor).length, 2, "Touch fixture context changed");
const source = base.replace(anchor, tablet + "\n" + anchor);
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
await plugin({
  name: "raster-touch-tablet",
  setup(builder) {
    builder.onLoad({filter: /raster-touch-capture-browser[.]ts$/}, () => ({
      contents: source, loader: "ts", resolveDir: dirname(target),
    }));
  },
});
await import(target);
