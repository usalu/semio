/** ⚖️ The release question, the same steps on two builds: the saved 400-object document, select all + duplicate (to 800), then duplicate again or set the layer of all 800.
 * Per step: whole or trap, seconds; after a trap: is Restart offered and is the document whole. usage: duplicate-release-run.mjs <url>   SECOND=duplicate|layer */
import assert from "node:assert/strict";
import { constants, cpSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { chromium } from "playwright";
import { anchorDrawing } from "./drawn-points.mjs";

const url = process.argv[2], port = new URL(url).port, sleep = ms => new Promise(r => setTimeout(r, ms)), second = process.env.SECOND ?? "duplicate";
const shape = "#cad-play-shape .semio-world-3d-host", ORIGIN = "127.0.0.1:8793";
const modifier = process.platform === "darwin" ? "Meta" : "Control";
const dir = mkdtempSync(join(tmpdir(), "cad-duplicate-"));
const artifacts = new URL("../🗑️generated/duplicate-release/", import.meta.url);
const cleanProfile = () => rmSync(dir, { recursive: true, force: true });
const profile = process.env.CAD_TEST_PROFILE ?? join(homedir(), ".sbc", "saved-sessions", "edits400");
const context = await (async () => {
  cpSync(profile, dir, { recursive: true, mode: constants.COPYFILE_FICLONE });
  for (const gone of ["Default/Cache", "Default/Code Cache", "SingletonLock", "SingletonCookie", "SingletonSocket"]) rmSync(join(dir, gone), { recursive: true, force: true });
  return chromium.launchPersistentContext(dir, { channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined), headless: true, viewport: { width: 1400, height: 900 }, args: [...(process.platform === "darwin" ? ["--use-angle=metal"] : []), "--enable-gpu", "--ignore-gpu-blocklist", `--host-resolver-rules=MAP ${ORIGIN} ${new URL(url).host}`] });
})().catch(error => { cleanProfile(); throw error; });
const page = anchorDrawing(await context.newPage()), lines = [];
page.on("console", m => lines.push(`${m.type()} ${m.text().replace(/\s+/g, " ").slice(0, 900)}`));
page.on("pageerror", error => lines.push(`page error ${error.message}`));
page.on("crash", () => lines.push("page crashed"));
const ids = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.instancesJson ?? "[]").map(item => item.id).sort(), shape).catch(() => []);
const count = async () => (await ids()).length;
const chosen = () => page.evaluate(sel => JSON.parse(document.querySelector(sel)?.dataset.selectionJson ?? "{}").selectedIds?.length ?? 0, shape).catch(() => 0);
const trapped = () => lines.find(l => /actor-trapped|worker fault|InvariantViolated|job receipt refused/.test(l));
const documents = () => page.locator('[data-semio-browser-documents]:visible').first();
const reportOpening = async () => ({
  documentState: await documents().getAttribute("data-semio-browser-documents", { timeout: 1000 }).catch(() => null),
  status: (await page.locator('[role="status"], [role="alert"]').allTextContents()).slice(-6),
  errors: lines.filter(line => /^(?:error|warning|page)/u.test(line)).slice(-8),
});
const settle = async least => {
  let n = 0, last = -1, nextNotice = 30_000;
  const started = Date.now();
  for (; Date.now() - started < 240_000; await sleep(2000)) {
    n = await count();
    if (n >= least && n === last) break;
    last = n;
    if (Date.now() - started >= nextNotice) {
      console.log("Waiting for the drawing", JSON.stringify({ objects: n, expected: least, ...await reportOpening() }));
      nextNotice += 30_000;
    }
  }
  return n;
};
const readSavedDocument = async () => {
  const listing = documents().locator('[data-semio-browser-document-action="list"]');
  if (await listing.getAttribute("aria-expanded") !== "true") await listing.click();
  await documents().and(page.locator('[data-semio-browser-documents="saved"]')).waitFor({ timeout: 180_000 });
  const id = await documents().locator('[data-semio-browser-document][aria-current="true"]').getAttribute("data-semio-browser-document");
  assert.ok(id, "No saved document is selected");
  return id;
};
/* the key first, then the menu entry: an older build may hear only one of them */
const selectAll = async least => {
  const waited = async ms => { for (const t = Date.now(); Date.now() - t < ms && await chosen() < least; ) await sleep(300); return chosen(); };
  await page.mouse.click(680, 250); await sleep(600); await page.keyboard.press(`${modifier}+a`);
  if (await waited(20000) < least) { await page.getByText("Actions", { exact: true }).first().click(); await sleep(900); await page.locator("[role^=menuitem]").filter({ hasText: /Select All/ }).first().click({ timeout: 15000 }); await waited(40000); }
  await sleep(4000);
  return chosen();
};
const duplicate = async () => { await page.getByText("Actions", { exact: true }).first().click(); await sleep(900); await page.locator("[role^=menuitem]").filter({ hasText: /(?<![\p{L}])Duplicate Object(?![\p{L}])/u }).last().click({ timeout: 15000 }); };
/* what the screen offers after a trap, whether the editor still takes a command, and what a reload brings back */
/* what the screen offers after a trap, whether the editor comes back by itself and takes a new object, and what a manual reload brings back */
async function afterTrap(before) {
  const from = Date.now(), seconds = () => Math.round((Date.now() - from) / 1000);
  const opening = () => page.evaluate(() => (document.body.innerText.match(/Opening…[^\n]*|The editor stopped|Plugin Recovery|Reading your document[^\n]*/) ?? [""])[0]);
  const shown = [];
  let restarting = false, back = null;
  while (seconds() < 180 && back === null) {
    await sleep(2000);
    const now = await opening();
    if (now) { restarting = true; const word = now.replace(/[·0-9]+ ?s?$/, "").trim(); if (!shown.includes(word)) shown.push(word); }
    else if (restarting || seconds() > 60) back = seconds();
  }
  if (process.env.SHOT) await page.screenshot({ path: process.env.SHOT });
  const restart = await page.getByRole("button", { name: /^Restart/ }).first().isVisible().catch(() => false);
  await sleep(4000);
  const notice = () => page.locator("[data-semio-restarted]").innerText().then(t => t.replace(/\s+/g, " ").trim(), () => "");
  await sleep(20000);
  const said = await page.locator("[data-semio-restarted]").count() ? await notice() : "";
  if (process.env.NOTICE) await page.screenshot({ path: process.env.NOTICE });
  let closed = "";
  if (said) { await page.locator("[data-semio-restarted] button").click(); await sleep(1000); closed = (await page.locator("[data-semio-restarted]").count()) ? ", Close does NOT close it" : ", closed by its button"; }
  console.log(`notice 24 s after it is editable: ${said ? `«${said}»${closed}` : "NONE"}`);
  const had = await count();
  await page.mouse.click(680, 250); await sleep(600); await page.keyboard.press("Shift+B"); await sleep(600);
  for (const [x, y] of [[95, 320], [150, 342], [150, 280]]) { await page.mouse.click(x, y); await sleep(400); }
  await sleep(12000);
  const works = await count() === had + 1;
  await page.reload();
  const n = await settle(before);
  return `${restarting ? `restarts by itself, shows «${shown.join("» «")}»` : "no restart seen"}${back === null ? ", still not back after 180 s" : `, back after ${back} s`}; ${restart ? "a Restart button is there" : "no Restart button"}; a new box then ${works ? "works" : "does NOT work"}; after a manual reload ${n} objects (${before} before the step${works ? ", plus the box" : ""})`;
}
/** one step: run `act`, wait until `done`, or a trap */
async function step(name, act, done) {
  const before = await count();
  lines.length = 0;
  const from = Date.now();
  await act();
  let ok = false;
  while (!ok && !trapped() && Date.now() - from < 180000) { await sleep(500); ok = await done(before); }
  const took = ((Date.now() - from) / 1000).toFixed(1);
  if (ok) { await sleep(8000); if (!trapped() && await done(before)) return [true, `${name}: whole after ${took} s (${before} → ${await count()})`]; }
  const line = trapped();
  mkdirSync(artifacts, { recursive: true });
  writeFileSync(new URL(`release-${port}-${second}-${name.replace(/\W+/g, "-")}.txt`, artifacts), lines.join("\n") + "\n");
  return [false, `${name}: ${line ? "TRAP" : "NOTHING HAPPENED"} after ${took} s${line ? ` «${line.slice(0, 160)}»` : ""} | ${await afterTrap(before)}`];
}
const said = [];
const doubled = prior => async () => {
  const current = await ids();
  const unique = new Set(current);
  return current.length === 2 * prior.length && unique.size === current.length && prior.every(id => unique.has(id));
};
async function qualify() {
  await page.goto(`http://${ORIGIN}/`);
  const n = await settle(400);
  await sleep(5000);
  said.push(`opened ${n}`);
  assert.ok(n >= 400, `The fixture only opened ${n} objects`);
  console.log(`Opened the fixture with ${n} objects`);
  const selected = await selectAll(n);
  said.push(`${selected} selected`);
  assert.equal(selected, n, "First selection did not include every object");
  if (process.env.LOOK) { await page.screenshot({ path: process.env.LOOK + ".selected.png" }); console.log("selectionJson:", (await page.evaluate(sel => document.querySelector(sel).dataset.selectionJson ?? "none", shape)).slice(0, 60)); console.log(lines.filter(l => !/TRACE/.test(l) && /^(error|warning)|select|refus|reject|fail/i.test(l)).slice(0, 6).join("\n")); }
  if (process.env.LOOK) { await page.getByText("Actions", { exact: true }).first().click(); await sleep(1500); await page.screenshot({ path: process.env.LOOK }); console.log((await page.locator("[role^=menuitem]").allInnerTexts()).join(" | ").replace(/\n/g, " ")); return; }
  const [first, one] = await step("duplicate 400", duplicate, doubled(await ids()));
  said.push(one);
  console.log(one);
  if (!first) process.exitCode = 1;
  if (first) {
    await sleep(5000);
    const prior = await ids();
    const picked = await selectAll(prior.length);
    assert.equal(picked, prior.length, "Second selection did not include every object");
    if (second === "duplicate") {
      const [whole, result] = await step(`duplicate ${picked} selected`, duplicate, doubled(prior));
      said.push(result);
      console.log(result);
      if (!whole) process.exitCode = 1;
      else {
        const committed = await ids();
        const document = await readSavedDocument();
        console.log(`The browser reports ${committed.length} objects saved before reload`);
        await page.reload();
        await settle(committed.length);
        assert.deepEqual(await ids(), committed, "Reload did not preserve the exact committed objects");
        assert.equal(await readSavedDocument(), document, "Reload selected a different saved document");
        said.push(`reload preserved ${committed.length} object IDs`);
      }
    }
    else {
      if (!await page.locator('[id$="color.input"]').count()) { await page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click(); await sleep(5000); }
      const layer = page.locator('[id$="object.layer.select"], [id$="object.layer"] [role=combobox]').first();
      const name = () => layer.innerText().then(t => t.trim(), () => "");
      let target = "";
      const [whole, result] = await step(`layer of ${picked} selected`, async () => { const was = await name(); await layer.click(); const options = page.locator("[role=option]"); await options.first().waitFor({ timeout: 20000 }); const texts = (await options.allInnerTexts()).map(t => t.trim()); target = [1, 2].map(i => texts[i]).find(t => t !== was); await options.filter({ hasText: target }).first().click(); }, async () => (await name()) === target);
      said.push(result);
      if (!whole) process.exitCode = 1;
    }
  }
}
try {
  await qualify();
} catch (error) {
  said.push(`script stopped: ${error.message.replace(/\s+/g, " ").slice(0, 500)}`);
  process.exitCode = 1;
} finally {
  await context.close().catch(() => {});
  cleanProfile();
}
console.log(said.join(" ;; "));
