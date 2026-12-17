/** 🎨️ Check neutral gesture ordering with an independent Chromium canvas oracle. */
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";

const input = await Bun.file(resolve(import.meta.dir, "editor-gesture-order-dec13.json")).json();
process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(), "tools", "ms-playwright");
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const browser = await chromium.launch({headless:true,args:["--use-angle=swiftshader","--enable-unsafe-swiftshader","--renderer-process-limit=1"]});
try {
  const page = await browser.newPage({viewport:{width:40,height:28},deviceScaleFactor:1});
  page.setDefaultTimeout(30000);
  const result = await page.evaluate((f: any) => {
    const canvas = document.createElement("canvas");
    [canvas.width,canvas.height] = f.size;
    const ctx = canvas.getContext("2d")!;
    const base = f.layers.map((l: any) => ({...l,rect:[...l.rect]}));
    const moved = base.map((l: any) => l.id === f.gesture.target ? {...l,rect:[l.rect[0]+f.gesture.translate[0],l.rect[1]+f.gesture.translate[1],l.rect[2],l.rect[3]]} : l);
    const append = [...base,moved.find((l: any) => l.id === f.gesture.target)];
    const render = (layers: any[],checks: any[],overlay: boolean) => {
      ctx.clearRect(0,0,canvas.width,canvas.height);
      for (const layer of overlay ? [...layers,f.overlay] : layers) {
        ctx.fillStyle = `rgba(${layer.rgba[0]},${layer.rgba[1]},${layer.rgba[2]},${layer.rgba[3]/255})`;
        ctx.fillRect(...layer.rect as [number,number,number,number]);
      }
      return checks.map((c: any) => {
        const [x,y] = c.point;
        const pixel = Array.from(ctx.getImageData(x,y,1,1).data);
        const hit = [...layers].reverse().find((l: any) => x >= l.rect[0] && y >= l.rect[1] && x < l.rect[0]+l.rect[2] && y < l.rect[1]+l.rect[3])?.id ?? null;
        return {pixel,hit};
      });
    };
    return {base:render(base,f.checks.base,false),transformed:render(moved,f.checks.transformed,true),appendOnly:render(append,f.checks.appendOnly,false),fallback:render(base,f.checks.base,false),cancel:render(base,f.checks.base,false),groups:moved.map((l: any) => [l.id,l.group])};
  },input);
  for (const key of ["base","transformed","appendOnly","fallback","cancel"]) {
    const expected = input.checks[key === "fallback" || key === "cancel" ? "base" : key];
    for (let i=0;i<expected.length;i++) {
      const got=result[key][i], want=expected[i];
      if (JSON.stringify(got.pixel)!==JSON.stringify(want.pixel) || ("hit" in want && got.hit!==want.hit)) throw Error(`${key}[${i}] ${JSON.stringify({got,want})}`);
    }
  }
  if (JSON.stringify(result.groups)!==JSON.stringify(input.layers.map((l: any) => [l.id,l.group]))) throw Error("group or order changed");
  console.log(JSON.stringify({chromium:browser.version(),result}));
} finally { await browser.close(); }
