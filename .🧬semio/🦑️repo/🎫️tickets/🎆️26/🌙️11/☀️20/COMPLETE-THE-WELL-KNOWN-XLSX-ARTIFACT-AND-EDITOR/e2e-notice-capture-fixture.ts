import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {join, resolve} from "node:path";
import {captureShellNotices} from "./e2e-notice-capture.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const {ensureRepositoryBrowserPathV1} = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts"));
ensureRepositoryBrowserPathV1(root, process.env);
const {chromium} = createRequire(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/package.json"))("playwright") as typeof import("playwright");

const browser = await chromium.launch({args: ["--disable-gpu"]});
try {
  const page = await browser.newPage({viewport: {width: 480, height: 320}});
  await page.addInitScript(captureShellNotices);
  await page.goto("data:text/html,<main></main>");
  const react = '<div data-semio-transient-notice data-notice-code="shell.documentTransfer.file-saved">Saved “Budget.xlsx”.</div>';
  const native = '<div id="mount" data-semio-wgpu-accessibility><div role="status" data-window="shell.chrome" data-node-key="shell.notice" aria-label="„Budget.xlsx“ geöffnet." aria-describedby="code"></div><span id="code">shell.documentTransfer.file-opened</span></div>';
  const surface = page.locator("main");
  const paint = (html: string) => surface.evaluate((element, source) => { element.innerHTML = source; }, html);
  const notices = () => page.evaluate(() => (window as unknown as {__notices: string[]}).__notices);
  await paint(react + native);
  assert.deepEqual(await notices(), [
    "shell.documentTransfer.file-saved|Saved “Budget.xlsx”.",
    "shell.documentTransfer.file-opened|„Budget.xlsx“ geöffnet.",
  ]);
  await surface.locator("#mount").evaluate(element => { element.outerHTML = element.outerHTML; });
  assert.equal((await notices()).length, 2, "Native frame repaint does not repeat the visible notice");
  await surface.locator("#mount").evaluate(element => { element.remove(); });
  await surface.evaluate((element, html) => { element.insertAdjacentHTML("beforeend", html); }, native);
  assert.equal((await notices()).length, 3, "A notice can recur after dismissal");
  await page.goto("data:text/html,<main>Reload</main>");
  assert.deepEqual(await notices(), []);
  console.log("Chromium passed React and native notice capture, repaint, dismissal and reload");
} finally {
  await browser.close();
}
