// 🐢️ Does every window's governing verification reach its final text on a slow processor, after opening and after one edit: node site-slow-cpu-probe.mjs <url> <rate> <norm …>
const { chromium } = await import("playwright");
const [url, rate, ...norms] = process.argv.slice(2);
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
for (const norm of norms) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1400 }, locale: "en-US" }), page = await context.newPage();
  const session = await context.newCDPSession(page);
  await session.send("Emulation.setCPUThrottlingRate", { rate: Number(rate) });
  const read = () => page.evaluate(() => Object.fromEntries([...document.querySelectorAll("[data-surface-window-id]")].map(window_ => {
    const name = window_.dataset.surfaceWindowId.split(":").pop(), text = window_.innerText.replace(/[▚▒┃░█]+/g, " ");
    return [name, /-checks$/.test(name) ? [String(text.length), (text.match(/[✓✗?∅][^\n]*(Compliance|Does not comply|Nothing checked)[^\n]*(\n[^\n]*){0,1}/)?.[0] ?? "").replace(/\s+/g, " ")] : [...new Set(text.split("\n").map(line => line.replace(/\s+/g, " ").trim()).filter(line => /not verified|not computed|not calculated|Unverified basis|Calculating|Pending|[✓✗?∅] (Pass|Fail|Info|Unverified)/i.test(line)))].slice(0, 6)];
  })));
  const settle = async began => {
    let last = "", changed = Date.now(), seen;
    while (Date.now() - changed < 45000 && Date.now() - began < 600000) {
      await page.waitForTimeout(2000);
      seen = await read().catch(() => seen);
      const now = JSON.stringify(seen);
      if (now !== last) (last = now), (changed = Date.now());
    }
    const whole = await page.evaluate(() => Object.fromEntries([...document.querySelectorAll("[data-surface-window-id$=-room-table]")].map(window_ => [window_.dataset.surfaceWindowId.split(":").pop(), window_.innerText.replace(/[▚▒┃░█]+/g, " ").replace(/\s+/g, " ").slice(0, 700)]))).catch(() => ({}));
    return { whole, seconds: Math.round((changed - began) / 1000), settled: Date.now() - changed >= 45000, seen };
  };
  const print = (label, result) => {
    console.log(`## ${norm} x${rate} ${label}: last change after ${result.seconds} s${result.settled ? "" : " (NOT settled after 10 min)"}`);
    for (const [name, lines] of Object.entries(result.seen ?? {})) if (lines.length) console.log(`  ${name}: ${lines.join(" ¦ ").slice(0, 420)}`);
    for (const [name, text] of Object.entries(result.whole ?? {})) console.log(`  whole ${name}: ${text}`);
  };
  try {
    let began = Date.now();
    await page.goto(`${url}/#${norm}`, { timeout: 180000 });
    await page.locator("[role=treeitem]").first().waitFor({ timeout: 300000 });
    print("open", await settle(began));
    const field = page.locator("[data-surface-window-id]:not([data-surface-window-id$=-properties]):not([data-surface-window-id$=-checks]) input:visible").filter({ hasNot: page.locator("[placeholder]") });
    let target = null;
    for (let i = 0; i < Math.min(await field.count(), 40) && !target; i++) if (/^[1-9]\d*([.,]\d+)?$/.test(await field.nth(i).inputValue())) target = field.nth(i);
    if (!target) throw Error("no number field outside Properties");
    const held = await target.inputValue(), id = await target.evaluate(node => node.closest("[role=treeitem]")?.id ?? node.id), typed = String(Math.round(Number(held.replace(",", ".")) * 1.1 * 1000) / 1000);
    console.log(`  edit ${id.slice(-90)}: ${held} -> ${typed}`);
    began = Date.now();
    await target.click({ timeout: 60000 });
    await target.press("ControlOrMeta+a");
    await target.pressSequentially(typed, { delay: 120 });
    await target.press("Enter");
    print("edit", await settle(began));
  } catch (error) {
    console.log(`## ${norm} x${rate} ERROR ${error.message.split("\n")[0]}`);
  }
  await context.close().catch(() => {});
}
await browser.close();
