import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const repository = process.cwd();
const out = resolve(repository, "✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🌐️site");
const { chromium } = createRequire(resolve(repository, "package.json"))("playwright");
const mark = `data:image/svg+xml;base64,${readFileSync(resolve(repository, "🧰️framework/🔨️modules/🖼️assets/🪧️logos/🛡️emblem/🌘️dark-round/🖋️vector.svg")).toString("base64")}`;
const browser = await chromium.launch({ channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  const page = await browser.newPage();
  const render = async (width, height, body, name) => {
    await page.setViewportSize({ width, height });
    await page.setContent(`<!doctype html><style>html,body{margin:0;width:${width}px;height:${height}px;background:#001117;color:#f7f3e3;font-family:system-ui,sans-serif}</style>${body}`);
    await page.locator("img").evaluate(image => image.decode());
    await page.screenshot({ path: resolve(out, name) });
  };
  await render(1200, 630, `<div style="display:flex;align-items:center;gap:56px;height:100%;padding:0 80px"><img alt="" src="${mark}" width="320" height="320"><div><div style="font-size:88px;font-weight:700">semio · glTF</div><p style="font-size:34px;margin:24px 0 8px">View and edit glTF models in the browser.</p><p lang="de" style="font-size:34px;margin:0">glTF-Modelle im Browser ansehen und bearbeiten.</p></div></div>`, "social.png");
  for (const size of [192, 512]) await render(size, size, `<img alt="" src="${mark}" width="${size}" height="${size}" style="display:block">`, `icon-${size}.png`);
} finally {
  await browser.close();
}
