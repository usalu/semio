/** ✅️ One pass over what a visitor does, each in its own step with a screenshot: start page, cold start 2D and 3D with times, 2D to 3D switch, undo and redo, adding a node, save and reload, German, and the upgrade of a profile that visited the published site: `checks.mjs <site> <published> <out folder> [step]...`; serves 127.0.0.1:6199 itself. */
import { spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { base, open, look, settle, swapGate } from "./matrix-browser.mjs";
const [site, published, out, ...only] = process.argv.slice(2);
mkdirSync(out, { recursive: true });
const report = {};
let server;
const serve = async (folder) => {
  if (server) { server.kill(); await new Promise((resolve) => server.once("exit", resolve)); }
  server = spawn("python3", ["-I", "site-serve.py", folder, "🗑️generated/graft/server.log"], { stdio: "ignore" });
  await new Promise((resolve) => setTimeout(resolve, 1500));
};
const pixels = async (page, editor) => {
  const png = (await page.screenshot()).toString("base64");
  return page.evaluate(async ({ png, editor }) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height), context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = editor === "2d" ? context.getImageData(800, 140, 630, 620).data : context.getImageData(1000, 200, 420, 255).data;
    let n = 0;
    for (let i = 0; i < data.length; i += 4) {
      const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
      if (editor === "2d" ? r + g + b < 62 || (Math.abs(r - 128) < 10 && Math.abs(g - 128) < 10 && Math.abs(b - 128) < 10) : r > 75 && r < 200 && Math.abs(r - g) < 14 && Math.abs(g - b) < 14) n++;
    }
    return n;
  }, { png, editor });
};
const until = async (page, editor, limit = 90000) => {
  const started = Date.now();
  await page.getByRole("combobox").first().waitFor({ timeout: limit });
  while (Date.now() - started < limit) {
    if ((await pixels(page, editor)) > 1500) return (Date.now() - started) / 1000;
    await page.waitForTimeout(500);
  }
  return null;
};
const value = (page) => page.evaluate(() => Number(((document.body.innerText + [...document.querySelectorAll("[aria-label]")].map((e) => e.getAttribute("aria-label")).join("\n")).match(/Width, slider, value ([0-9.]+)/) ?? [])[1]));
const menu = async (page, top, item) => {
  await page.getByText(top, { exact: true }).first().click();
  await page.waitForTimeout(800);
  await page.locator('[role^="menuitem"]', { hasText: item }).first().click({ timeout: 8000 });
  await page.waitForTimeout(1500);
};
const widgets = async (page) => {
  const tab = page.getByText("Inspection", { exact: true }).first(), read = () => page.evaluate(() => (document.body.innerText.match(/Widgets: (\d+)/) ?? [])[1] ?? null);
  const open = (await read()) !== null;
  if (!open) { await tab.click(); await page.waitForTimeout(1200); }
  const n = await read();
  if (!open) { await tab.click(); await page.waitForTimeout(500); }
  return n;
};
const drag = async (page) => { await page.mouse.move(110, 483); await page.mouse.down(); await page.mouse.move(128, 483, { steps: 5 }); await page.mouse.up(); await page.waitForTimeout(8000); };
const step = async (name, run) => {
  if (only.length && !only.includes(name)) return;
  let session;
  try {
    swapGate();
    session = await open();
    report[name] = await run(session.page);
    await session.page.screenshot({ path: `${out}/${name}.png` });
  } catch (error) {
    report[name] = { failure: String(error).slice(0, 300) };
    await session?.page.screenshot({ path: `${out}/${name}.png` }).catch(() => undefined);
  }
  if (report[name] && typeof report[name] === "object") report[name].errors = [...new Set((session?.errors ?? []).map((e) => e.slice(0, 160)))].slice(0, 4);
  await session?.context.close();
  writeFileSync(`${out}/report-${name}.json`, JSON.stringify(report[name], null, 1));
  console.log(name, JSON.stringify(report[name]));
};

await serve(site);
await step("start", async (page) => { await page.goto(base); await page.waitForTimeout(3000); return { links: await page.locator("a[href^='#/']").allTextContents() }; });
for (const editor of ["2d", "3d"]) await step(`cold-${editor}`, async (page) => { await page.goto(`${base}#/generation${editor}`); return { drawingAfter: await until(page, editor), ...(await look(page)) }; });
await step("switch", async (page) => {
  await page.goto(`${base}#/generation2d`);
  const first = await until(page, "2d");
  await page.getByText(/All editors/).first().click();
  await page.waitForTimeout(2000);
  await page.getByText("Open Procedural 3D").click();
  return { first, second: await until(page, "3d"), ...(await look(page)) };
});
await step("edit", async (page) => {
  await page.goto(`${base}#/generation2d`);
  await settle(page, 45000);
  const seen = { start: await value(page) };
  await drag(page); seen.dragged = await value(page);
  await menu(page, "Edit", "Undo"); await page.waitForTimeout(5000); seen.undo = await value(page);
  await menu(page, "Edit", "Redo"); await page.waitForTimeout(5000); seen.redo = await value(page);
  seen.widgets = await widgets(page);
  await menu(page, "Create", "Add Widget");
  await page.getByText("Execute").last().click({ timeout: 8000 }); await page.waitForTimeout(6000);
  seen.afterAdd = await widgets(page);
  await page.keyboard.press("Escape");
  await page.mouse.move(560, 572); await page.mouse.down(); await page.mouse.move(470, 470, { steps: 8 }); await page.mouse.move(412, 389, { steps: 8 }); await page.mouse.up();
  await page.waitForTimeout(6000);
  await page.screenshot({ path: `${out}/connected.png` });
  await page.reload(); await page.waitForTimeout(20000);
  seen.reloaded = { value: await value(page), widgets: await widgets(page), drawing: (await pixels(page, "2d")) > 1500 };
  await page.screenshot({ path: `${out}/reloaded.png` });
  await page.mouse.click(522, 605); await page.waitForTimeout(2000);
  await page.keyboard.press("Delete"); await page.waitForTimeout(6000);
  seen.afterDelete = await widgets(page);
  const file = page.waitForEvent("download", { timeout: 30000 }).catch(() => null);
  await menu(page, "File", "Export Document");
  seen.exported = (await file)?.suggestedFilename() ?? null;
  return seen;
});
await step("delete", async (page) => {
  await page.goto(`${base}#/generation2d`);
  await settle(page, 45000);
  await menu(page, "Create", "Add Widget");
  await page.getByText("Execute").last().click({ timeout: 8000 }); await page.waitForTimeout(6000);
  const seen = { added: await widgets(page) };
  await page.keyboard.press("Escape");
  await page.reload(); await page.waitForTimeout(20000);
  await page.screenshot({ path: `${out}/delete-before.png` });
  const title = await page.getByText("Slider", { exact: true }).last().boundingBox().catch(() => null);
  seen.clicked = title ? [Math.round(title.x + title.width / 2), Math.round(title.y + title.height / 2)] : [522, 545];
  await page.mouse.click(...seen.clicked); await page.waitForTimeout(2000);
  await page.screenshot({ path: `${out}/delete-selected.png` });
  await page.keyboard.press("Delete"); await page.waitForTimeout(6000);
  seen.afterDelete = await widgets(page);
  return seen;
});
await step("overlap", async (page) => {
  await page.goto(`${base}#/generation2d`);
  await settle(page, 45000);
  await menu(page, "Create", "Add Widget");
  await page.getByText("Execute").last().click({ timeout: 8000 }); await page.waitForTimeout(6000);
  const seen = { added: await widgets(page) };
  await page.keyboard.press("Escape"); await page.waitForTimeout(1000);
  await page.mouse.click(522, 545); await page.waitForTimeout(3000);
  await page.screenshot({ path: `${out}/overlap-list.png` });
  seen.list = await page.evaluate(() => (document.body.innerText.match(/Select target[\s\S]{0,60}/) ?? [null])[0]);
  await page.mouse.move(590, 595); await page.waitForTimeout(500); await page.mouse.down(); await page.waitForTimeout(150); await page.mouse.up();
  await page.waitForTimeout(2000);
  await page.screenshot({ path: `${out}/overlap-picked.png` });
  await page.keyboard.press("Delete"); await page.waitForTimeout(8000);
  seen.afterDelete = await widgets(page);
  await page.screenshot({ path: `${out}/overlap-deleted.png` });
  await page.mouse.click(500, 650); await page.waitForTimeout(2000);
  await page.screenshot({ path: `${out}/overlap-direct.png` });
  await page.keyboard.press("Delete"); await page.waitForTimeout(8000);
  seen.afterDirectDelete = await widgets(page);
  await page.reload();
  seen.reloadDrawn = await until(page, "2d");
  await page.waitForTimeout(3000);
  seen.reloaded = { widgets: await widgets(page), value: await value(page), drawing: (await pixels(page, "2d")) > 1500, ...(await look(page)) };
  return seen;
});
await step("export-2d", async (page) => {
  await page.goto(`${base}#/generation2d`);
  await settle(page, 45000);
  await menu(page, "File", "Export Drawing");
  const file = page.waitForEvent("download", { timeout: 25000 }).catch(() => null);
  await page.getByText("Execute", { exact: true }).last().click({ timeout: 8000 });
  return { file: (await file)?.suggestedFilename() ?? null, ...(await look(page)) };
});
await step("export-3d", async (page) => {
  await page.goto(`${base}#/generation3d`);
  await until(page, "3d");
  await page.waitForTimeout(8000);
  const file = page.waitForEvent("download", { timeout: 60000 }).catch(() => null);
  await menu(page, "File", "Export");
  await page.getByText("Execute").last().click({ timeout: 8000 }).catch(() => undefined);
  return { file: (await file)?.suggestedFilename() ?? null, ...(await look(page)) };
});
await step("graph-ux", async (page) => {
  await page.goto(`${base}#/generation2d`);
  await settle(page, 45000);
  const texts = () => page.evaluate(() => [...new Set([...document.querySelectorAll('[role="tooltip"], [role="menu"], [role="listbox"], [role="dialog"], input[type="search"]')].map((e) => `${e.getAttribute("role") ?? "search"}: ${e.textContent.trim().slice(0, 160)}`))].slice(0, 6));
  const seen = {};
  await page.mouse.move(478, 364); await page.waitForTimeout(1500); seen.hover = await texts(); await page.screenshot({ path: `${out}/ux-hover.png` });
  await page.mouse.down(); await page.waitForTimeout(900); await page.mouse.up(); await page.waitForTimeout(800); seen.longPress = await texts(); await page.screenshot({ path: `${out}/ux-long-press.png` });
  await page.keyboard.press("Escape"); await page.mouse.click(300, 700); await page.keyboard.press("/"); await page.waitForTimeout(800); await page.keyboard.type("circ"); await page.waitForTimeout(1500);
  seen.search = await texts(); await page.screenshot({ path: `${out}/ux-search.png` });
  return seen;
});
await step("german", async (page) => {
  await page.goto(base); await page.getByText("Deutsch", { exact: true }).click(); await page.waitForTimeout(1000);
  await page.getByText("Prozedural 2D öffnen").click();
  const drawingAfter = await until(page, "2d");
  return { drawingAfter, menu: await page.getByText("Datei", { exact: true }).count(), ...(await look(page)) };
});
await serve(published);
await step("upgrade", async (page) => {
  const scripts = () => page.evaluate(() => performance.getEntriesByType("resource").map((e) => decodeURIComponent(e.name)).filter((n) => /play-shell-[^/]*\.js$/.test(n)).map((n) => n.split("/").pop()));
  await page.goto(`${base}#/generation2d`);
  const before = { drawingAfter: await until(page, "2d"), scripts: await scripts() };
  await drag(page);
  before.savedValue = await value(page);
  await page.waitForTimeout(5000);
  await serve(site);
  await page.reload();
  const first = { drawingAfter: await until(page, "2d"), scripts: await scripts(), value: await value(page) };
  await page.screenshot({ path: `${out}/upgrade-first.png` });
  await page.reload();
  const second = { drawingAfter: await until(page, "2d"), scripts: await scripts(), value: await value(page) };
  return { before, first, second, ...(await look(page)) };
});
await step("rescue", async (page) => {
  await page.goto(`${base}#/generation2d`);
  await settle(page, 45000);
  await drag(page);
  await page.waitForTimeout(22000);
  const state = async () => ({ value: await value(page), pill: await page.evaluate(() => (document.body.innerText.match(/Computing[^\n]*|[0-9]+ not computed/) ?? [null])[0]), drawn: (await pixels(page, "2d")) > 1500 });
  const seen = { after30s: await state() };
  if (seen.after30s.drawn && !seen.after30s.pill) return { ...seen, stuck: false };
  await page.screenshot({ path: `${out}/stuck.png` });
  await page.mouse.move(128, 483); await page.mouse.down(); await page.mouse.move(116, 483, { steps: 5 }); await page.mouse.up();
  await page.waitForTimeout(30000);
  seen.afterSecondMove = await state();
  if (seen.afterSecondMove.drawn && !seen.afterSecondMove.pill) return { ...seen, stuck: true };
  await page.getByText("Cancel", { exact: true }).first().click({ timeout: 8000 }).catch((error) => (seen.cancel = String(error).slice(0, 100)));
  await page.waitForTimeout(3000);
  seen.afterCancel = await state();
  await page.getByText("Evaluate again", { exact: true }).first().click({ timeout: 8000 }).catch((error) => (seen.again = String(error).slice(0, 100)));
  await page.waitForTimeout(30000);
  seen.afterAgain = await state();
  return { ...seen, stuck: true };
});
server?.kill();
