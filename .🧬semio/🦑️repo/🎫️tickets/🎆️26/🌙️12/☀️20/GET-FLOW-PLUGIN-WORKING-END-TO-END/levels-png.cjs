/** 🖨️ Rasterizes the board picture sheets with headless Chromium, in tiles that stay readable: `levels-png.cjs <svg folder> <png folder> [name filter]`. */
const fs = require("node:fs"), path = require("node:path");
const repository = path.resolve(__dirname, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= path.join(repository, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = require(path.join(repository, "node_modules/playwright"));
const [from, to, filter = ""] = process.argv.slice(2), TILE_WIDTH = 1300, TILE_HEIGHT = 1000;
(async () => {
  fs.mkdirSync(to, { recursive: true });
  const browser = await chromium.launch();
  let written = 0;
  for (const name of fs.readdirSync(from).filter((entry) => entry.endsWith(".svg") && entry.includes(filter)).sort()) {
    const source = path.join(from, name), [, width, height] = /width='(\d+)' height='(\d+)'/.exec(fs.readFileSync(source, "utf8")).map(Number);
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: width <= 700 ? 2 : 1 });
    await page.goto(require("node:url").pathToFileURL(source).href);
    await page.evaluate(() => document.fonts.ready);
    const columns = Math.ceil(width / TILE_WIDTH), rows = Math.ceil(height / TILE_HEIGHT);
    for (let row = 0; row < rows; row++)
      for (let column = 0; column < columns; column++) {
        const x = column * TILE_WIDTH, y = row * TILE_HEIGHT, tile = columns * rows === 1 ? "" : `-r${row}c${column}`;
        await page.screenshot({ path: path.join(to, name.replace(".svg", `${tile}.png`)), clip: { x, y, width: Math.min(TILE_WIDTH, width - x), height: Math.min(TILE_HEIGHT, height - y) } });
        written++;
      }
    await page.close();
  }
  await browser.close();
  console.log(`${written} pictures in ${to}`);
})();
