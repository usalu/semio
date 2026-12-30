import { test, expect } from "bun:test";
import { createServer } from "node:http";
import { once } from "node:events";
import { fileURLToPath } from "node:url";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";
import fixture from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️text-framing/🧪️tests/🔣️.json" with { type: "json" };

test("measured affine text frames contain real shipped-font canvas pixels", async () => {
  const built = await Bun.build({ entrypoints: [fileURLToPath(new URL("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/📷️text-framing/🟦️.ts", import.meta.url))], target: "browser" });
  expect(built.success).toBe(true);
  const code = await built.outputs[0]!.text(), font = await readFile(new URL("../../../../../../../../🧰️framework/🔨️modules/🖼️assets/🔤️fonts/⌨️share-tech-mono/🏛️latin/📖️regular/🗜️compressed.woff2", import.meta.url));
  const server = createServer((request, response) => {
    if (request.url === "/module.js") response.writeHead(200,{"content-type":"text/javascript"}).end(code);
    else if (request.url === "/font.woff2") response.writeHead(200,{"content-type":"font/woff2"}).end(font);
    else response.writeHead(200,{"content-type":"text/html"}).end('<style>@font-face{font-family:"Share Tech Mono";src:url(/font.woff2)}</style>');
  });
  server.listen(0,"127.0.0.1"); await once(server,"listening");
  try {
    const browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL });
    try {
      const page = await browser.newPage();
      await page.goto(`http://127.0.0.1:${(server.address() as {port:number}).port}/`);
      const result = await page.evaluate(async (rows) => {
        await document.fonts.load('40px "Share Tech Mono"');
        const { canvasTextBoundsV1 } = await import('/module.js');
        return rows.map((layer) => {
          const canvas = document.createElement('canvas'); canvas.width=500; canvas.height=400;
          const ctx = canvas.getContext('2d')!, bounds = canvasTextBoundsV1(layer,ctx);
          ctx.transform(...layer.transform as [number,number,number,number,number,number]);
          ctx.font='40px "Share Tech Mono"'; ctx.textBaseline='alphabetic';
          layer.text.content.split('\n').forEach((line,index) => ctx.fillText(line,layer.x,layer.y+40+index*48));
          ctx.resetTransform(); const pixels = ctx.getImageData(0,0,canvas.width,canvas.height).data;
          let count=0, outside=0, minx=Infinity, miny=Infinity, maxx=-Infinity, maxy=-Infinity;
          for (let y=0;y<canvas.height;y++) for (let x=0;x<canvas.width;x++) if (pixels[(y*canvas.width+x)*4+3]) {
            count++; minx=Math.min(minx,x);miny=Math.min(miny,y);maxx=Math.max(maxx,x);maxy=Math.max(maxy,y); if (x < bounds[0]-2 || x > bounds[2]+2 || y < bounds[1]-2 || y > bounds[3]+2) outside++;
          }
          return { count, outside, bounds, pixelBounds:[minx,miny,maxx,maxy] };
        });
      }, fixture.browserCases);
      for (const row of result) { expect(row.count).toBeGreaterThan(0); expect(row.outside).toBe(0); expect(row.bounds[2]-row.bounds[0]).toBeGreaterThan(20); }
    } finally { await browser.close(); }
  } finally { server.closeAllConnections(); server.close(); }
}, 20_000);
