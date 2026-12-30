/** 🔬️ Copies the link of a restored form and opens it in a fresh profile, printing what the guest sees: `repo tools exec bun -- launch-link-probe.ts <origin>`. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const suite = join(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys");
const { chromium } = createRequire(join(suite, "🟦️.ts"))("@playwright/test") as typeof import("@playwright/test");
const { Forms } = await import(join(suite, "🧰️driver/🟦️.ts"));
const { journeyForm } = await import(join(suite, "🧰️driver/💾️backup/🟦️.ts"));
const [origin] = process.argv.slice(2), started = Date.now();
const log = (text: string) => console.log(`${((Date.now() - started) / 1000).toFixed(2)}s ${text}`);
const browser = await chromium.launch();
const open = async (name: string) => {
  const page = await (await browser.newContext({ locale: "en-US", baseURL: origin, viewport: { width: 1440, height: 900 } })).newPage();
  page.on("console", message => log(`${name} console.${message.type()} ${message.text().slice(0, 400)}`));
  return new Forms(page, "en", { annotations: [], attach: async () => {} } as never);
};
try {
  const author = await open("author"), form = journeyForm("en");
  await author.open();
  await author.restore(form);
  await author.clearClipboard();
  await (await author.transfer("copy-link")).click();
  await author.page.waitForTimeout(3000);
  const link = await author.clipboard();
  log(`link ${link.slice(0, 120)} (${link.length})`);
  const guest = await open("guest");
  await guest.page.addInitScript(() => new MutationObserver(records => { for (const record of records) for (const node of record.addedNodes) if (node instanceof Element) for (const notice of [node, ...node.querySelectorAll("[data-semio-transient-notice]")]) if (notice.matches("[data-semio-transient-notice]")) console.log(`notice ${notice.textContent}`); }).observe(document, { childList: true, subtree: true }));
  await guest.page.goto(link);
  for (let turn = 0; turn < 4; turn++) {
    await guest.page.waitForTimeout(2000);
    log(`guest title ${await guest.node("forms-try.title").textContent({ timeout: 1000 }).catch(() => "-")}`);
  }
  await guest.page.reload();
  await guest.page.waitForTimeout(6000);
  log(`guest title after a reload ${await guest.node("forms-try.title").textContent({ timeout: 1000 }).catch(() => "-")}`);
  await guest.page.screenshot({ path: "/private/tmp/claude-501/s/037368078642/scratchpad/dbg/link.png" });
  await guest.mode("design");
  log(`steps ${await guest.builder.innerText().then((text: string) => text.replace(/\n+/g, " | ").slice(0, 200))}`);
} finally {
  await browser.close();
}
