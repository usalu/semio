/** 🖼️ Draws the icons and the social preview of the glTF editor site from one original drawing of a cube; `make-images.mjs <rendered.png>` puts a rendered example into the social preview instead. */
import { createRequire } from "node:module";
import { mkdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
const { chromium } = createRequire(resolve(here, "../../../../../../../..", "package.json"))("playwright");
const cube = `<g stroke="#001117" stroke-width="6" stroke-linejoin="round"><polygon points="256,72 420,166 256,260 92,166" fill="#fa9500"/><polygon points="92,166 256,260 256,448 92,354" fill="#ff344f"/><polygon points="420,166 256,260 256,448 420,354" fill="#00d6c4"/></g>`;
mkdirSync(resolve(here, "assets"), { recursive: true });
const browser = await chromium.launch();
const page = await browser.newPage();
const shoot = async (name, width, height, svg) => {
  await page.setViewportSize({ width, height });
  await page.setContent(`<style>html,body{margin:0}svg{display:block}</style>${svg}`);
  await page.screenshot({ path: resolve(here, "assets", name) });
};
for (const size of [32, 192, 512]) await shoot(`icon-${size}.png`, size, size, `<svg width="${size}" height="${size}" viewBox="0 0 512 512"><rect width="512" height="512" fill="#001117"/>${cube}</svg>`);
const rendered = process.argv[2];
const picture = rendered ? `<image x="40" y="55" width="520" height="520" preserveAspectRatio="xMidYMid slice" href="data:image/png;base64,${readFileSync(resolve(rendered)).toString("base64")}"/>` : `<svg x="80" y="115" width="400" height="400" viewBox="0 0 512 512">${cube}</svg>`;
await shoot("social.png", 1200, 630, `<svg width="1200" height="630"><rect width="1200" height="630" fill="#001117"/>${picture}<text x="600" y="340" fill="#f7f3e3" font-family="system-ui,sans-serif" font-size="72">semio · glTF</text></svg>`);
await browser.close();
