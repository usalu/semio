import { readFile, writeFile } from "node:fs/promises";
import { strict as assert } from "node:assert";
const file = process.argv[2];
assert(file && file.endsWith("/journey-io-viewer-28.mjs"), "an explicit staged journey is required");
const before = "      await surface(\"editor\").locator(\"canvas:visible\").first().click({ position: { x: 5, y: 5 } });\n      await page.keyboard.press(\"ControlOrMeta+z\");\n      await waitLayers(before, \"new edit while the first raster page is held\");";
const after = "      const canvas = surface(\"editor\").locator(\"canvas:visible\").first();\n      const position = await canvas.evaluate(canvas => {\n        const box = canvas.getBoundingClientRect();\n        for (const y of [0.5, 0.3, 0.7, 0.1, 0.9]) for (const x of [0.5, 0.3, 0.7, 0.1, 0.9]) {\n          const point = { x: box.width * x, y: box.height * y };\n          if (document.elementFromPoint(box.left + point.x, box.top + point.y) === canvas) return point;\n        }\n        return null;\n      });\n      assert(position, \"The editor canvas has no unobscured pointer target\");\n      await canvas.click({ position });\n      await page.keyboard.press(\"ControlOrMeta+z\");\n      await waitLayers(before, \"new edit while the first raster page is held\");";
const source = await readFile(file,"utf8");
assert.equal(source.split(before).length,2,"journey source changed");
await writeFile(file,source.replace(before,after));
