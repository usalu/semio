/** 🥾️ Boot of the pinned note site: the first visit shows the sample, a reload shows only the stored note (no frame of the
 * sample without the stored block), no toast appears at boot, and text typed right after load stays in the stored note.
 * Usage: node 🐍️boot-journey.mjs (site served on SEMIO_PROBE_URL, default http://127.0.0.1:6081/). */
import { readFileSync } from "node:fs";
import { basename, join } from "node:path";
import { act, blocks, fresh, journey, palette, plain, ready, spot, until, url, utility } from "./🐍️journey-lib.mjs";

/** 🎞️ Records, per animation frame, the block ids on the canvas, the boot placeholder and every transient notice. */
const record = `(() => {
  const frames = (window.__boot = { frames: [], notices: new Set(), usableAt: null });
  let last = "";
  const sample = () => {
    const ids = [...document.querySelectorAll('[data-surface-id*="note-composite"] [data-ink-block-id]')].map((element) => element.getAttribute("data-ink-block-id")).sort().join(",");
    for (const notice of document.querySelectorAll("[data-semio-transient-notice]")) frames.notices.add(notice.textContent);
    if (frames.usableAt === null && document.querySelector("[data-semio-os-ready]") && ids !== "") frames.usableAt = performance.now();
    if (ids !== last) frames.frames.push({ at: Math.round(performance.now()), ids });
    last = ids;
    requestAnimationFrame(sample);
  };
  requestAnimationFrame(sample);
})();`;

const recorded = (page) => page.evaluate(() => ({ frames: window.__boot.frames, notices: [...window.__boot.notices], usableAt: Math.round(window.__boot.usableAt ?? -1) }));

const only = process.argv[2];
if (!only) await journey("boot", async (page, tools) => {
  const first = await recorded(page);
  const sample = await blocks(page);
  tools.check("first visit shows the sample", sample.length > 5, { blocks: sample.length, usableMs: first.usableAt });
  tools.check("first visit shows no toast", !first.notices.some((text) => /Example|Beispiel/.test(text)), first.notices);

  const marker = `marker-${Date.now()}`;
  await act(page, "addBlock", { kind: "note.sticky", x: 1100, y: 40 });
  const added = await until(page, (all) => all.length === sample.length + 1);
  const sticky = added.find((block) => !sample.some((known) => known.id === block.id));
  tools.check("a block was added", sticky !== undefined, marker);
  await page.waitForTimeout(2500);

  for (const attempt of [1, 2]) {
    await page.reload({ waitUntil: "domcontentloaded" });
    await ready(page);
    const seen = await recorded(page);
    const shown = seen.frames.filter((frame) => frame.ids !== "");
    tools.check(`reload ${attempt}: every frame with blocks holds the stored block`, shown.length > 0 && shown.every((frame) => frame.ids.includes(sticky.id)), { usableMs: seen.usableAt, frames: shown.map((frame) => ({ at: frame.at, count: frame.ids.split(",").length })) });
    tools.check(`reload ${attempt}: no toast`, !seen.notices.some((text) => /Example|Beispiel/.test(text)), seen.notices);
  }

  await page.reload({ waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready]") && document.querySelector('[data-surface-id*="note-composite"] [data-ink-block-id]'), undefined, { timeout: 180000, polling: "raf" });
  await utility(page, "Text", "Text");
  const at = await spot(page, 0.5, 0.85);
  await page.mouse.click(at.x, at.y);
  await page.waitForFunction(() => document.activeElement?.getAttribute("aria-label") === "Block text", undefined, { timeout: 8000 });
  await page.keyboard.type(marker);
  const outside = await spot(page, 0.9, 0.85);
  await page.mouse.click(outside.x, outside.y);
  const typed = await until(page, (all) => all.some((block) => plain(block).includes(marker)));
  tools.check("text typed right after load is in the stored note", typed.some((block) => plain(block).includes(marker)) && typed.some((block) => block.id === sticky.id), { blocks: typed.length });
}, { initScript: record });

/** 🙋️ Every way of choosing a document while the stored one is still loading must win over it. The boot is slowed with CPU
 * throttling so the gesture lands before the stored note; each way records whether it did. */
const MARK = "stored-marker";

/** 📦️ Keeps the sample as a document file, then stores a block of its own: the file is the "other document". */
let exported;
async function seed(page, tools) {
  const pending = page.waitForEvent("download", { timeout: 60000 });
  await palette(page, "Export Document", /^Export Document/);
  const download = await pending;
  exported = join(tools.out, download.suggestedFilename());
  await download.saveAs(exported);
  const before = await blocks(page);
  await act(page, "addBlock", { kind: "note.sticky", x: 1100, y: 40 });
  const added = fresh(before, await until(page, (now) => now.length > before.length));
  await page.waitForTimeout(2500);
  return added[0].id;
}

async function slowOpen(tools, at = url) {
  const next = await tools.context.newPage();
  const session = await tools.context.newCDPSession(next);
  await session.send("Emulation.setCPUThrottlingRate", { rate: 6 });
  await next.goto(at, { waitUntil: "domcontentloaded" });
  return { page: next, fast: () => session.send("Emulation.setCPUThrottlingRate", { rate: 1 }) };
}

const early = (page) => page.evaluate(() => document.querySelector("[data-semio-os-ready]") === null);
const picker = (page) => page.locator('[id="playground.navbar.fixture"]').first();

const dropped = (page) => page.evaluate(({ name, base64 }) => {
  const data = new DataTransfer();
  data.items.add(new File([Uint8Array.from(atob(base64), (c) => c.charCodeAt(0))], name, { type: "application/octet-stream" }));
  for (const type of ["dragover", "drop"]) document.body.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: data }));
}, { name: basename(exported), base64: readFileSync(exported).toString("base64") });

const ways = {
  "drop": dropped,
  "example picker": async (page) => {
    await picker(page).click({ timeout: 60000 });
    await page.getByRole("option", { name: "Demo", exact: true }).click();
  },
  "new": async (page) => {
    await picker(page).click({ timeout: 60000 });
    await page.getByRole("option", { name: "No example", exact: true }).click();
  },
  "import": async (page) => {
    const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
    await page.locator('[id="playground.navbar.fixture"]').first().waitFor({ timeout: 60000 });
    await palette(page, "Import Document", /^Import Document/);
    await (await chooser).setFiles(exported);
  },
};

for (const [name, choose] of Object.entries(ways).filter(([name]) => !only || only === name)) {
  await journey(`boot-choice-${name.replace(/ /g, "-")}`, async (page, tools) => {
    const stored = await seed(page, tools);
    await page.close();
    const slow = await slowOpen(tools);
    await slow.page.locator(name === "drop" ? "body" : '[id="playground.navbar.fixture"]').first().waitFor({ timeout: 120000 });
    const hit = await early(slow.page);
    await choose(slow.page);
    await slow.fast();
    await ready(slow.page);
    await slow.page.waitForTimeout(4000);
    const shown = await blocks(slow.page);
    await tools.shot(slow.page, name);
    console.log(`[${name}] options`, await slow.page.getByRole("option").allInnerTexts(), (await slow.page.locator("[data-semio-transient-notice]").allInnerTexts()).join(" | "));
    tools.check(`${name}: the gesture landed before the stored note was there`, hit);
    tools.check(`${name}: the chosen document is shown, not the stored one`, !shown.some((block) => block.id === stored), { blocks: shown.length, text: shown.map(plain).filter(Boolean).slice(0, 3) });
  });
}

if (!only || only === "query") await journey("boot-choice-example-query", async (page, tools) => {
  const stored = await seed(page, tools);
  await page.close();
  const asked = await tools.context.newPage();
  await asked.goto(`${url}?example=demo`, { waitUntil: "domcontentloaded" });
  await ready(asked);
  await asked.waitForTimeout(4000);
  const shown = await blocks(asked);
  tools.check("?example= shows the example, not the stored note", shown.length > 5 && !shown.some((block) => block.id === stored), { blocks: shown.length });
});
