/** 🧩️ The features mounted on 2026-12-26, each used once like a person does: several rows edited at once, a library bundle, hiding and isolating, plan view, arranging, the findings and the empty model.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {example, ready} from "./lib.ts";
import {ARTIFACT, activate, blur, command, control, deselect, families, listed, pick, undo} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "mounted", {count: 0});
page.on("console", (message: any) => {if (/warn|error/u.test(message.type()) && !/GL Driver|GPU stall/u.test(message.text())) console.log("MOUNTED", message.type(), message.text().slice(0, 420));});
await page.goto(context.url); await ready(context); await page.waitForTimeout(3000); await example(context, /bestest[ -]?600\b/iu); await page.waitForTimeout(3000);
const family = (id: string) => families().find(entry => entry.family === id)!, rows = (id: string) => listed(context, family(id));
const scene = () => page.evaluate(() => {const host = document.querySelector('[data-surface-id*="energy.model.3d"][data-meshes-json]'); return {meshes: JSON.parse(host?.getAttribute("data-meshes-json") ?? "[]").length, camera: host?.getAttribute("data-viewport-camera-json")?.slice(0, 120)};});
const find = (pattern: string) => page.evaluate((source: string) => document.body.innerText.match(new RegExp(source, "gu"))?.slice(0, 6), pattern);
const notes = () => page.evaluate(() => [...document.querySelectorAll('[role="status"],[role="alert"]')].map(node => (node.textContent ?? "").trim()).filter(Boolean).join(" / ").slice(0, 220));
const part = async (label: string, act: () => Promise<unknown>) => {try {console.log("MOUNTED", label, JSON.stringify(await act()), "|", await notes());} catch (error) {console.log("MOUNTED", label, "BROKE", String(error).split("\n")[0]!.slice(0, 260));} await page.screenshot({path: `${work}/mounted-${label.replace(/\W+/gu, "-")}.png`});};
const key = async (name: string) => {await blur(context); await page.keyboard.press(name); await page.waitForTimeout(1500);};
await part("multi edit", async () => {
  const walls = (await rows("surfaces")).filter(row => /Wall/u.test(row.text)).slice(0, 2);
  await deselect(context); await activate(context, ARTIFACT, walls[0]!.key); await page.waitForTimeout(700);
  await page.locator(`[id="${walls[1]!.id}"]`).first().focus(); await page.keyboard.press("Control+Space"); await page.waitForTimeout(1200);
  const heading = await find("[^\\n]*selected[^\\n]*"), field = await control(context, "surface.multiplier.input"), old = await field?.inputValue();
  await field?.fill("3"); await field?.press("Enter"); await page.waitForTimeout(2000);
  const read = async () => {const found: (string | undefined)[] = []; for (const wall of walls) {await pick(context, wall.key); found.push(await (await control(context, "surface.multiplier.input"))?.inputValue());} return found;};
  const after = await read(); await undo(context); await page.waitForTimeout(1500); return {heading, old, after, undone: await read()};
});
const zone = (await rows("zones"))[0]!;
await part("bundle", async () => {
  const before = [(await rows("people")).length, (await rows("lighting")).length, (await rows("equipment")).length]; await pick(context, zone.key);
  const section = page.getByText(/Bundles for the selected zones/u).first(); if (!await section.count()) return "no section"; await section.click(); await page.waitForTimeout(900);
  const entry = page.locator('[id*="energy-model-inspection.bundles."]').first(), label = await entry.textContent(); await entry.click(); await page.waitForTimeout(2500);
  const after = [(await rows("people")).length, (await rows("lighting")).length, (await rows("equipment")).length]; await undo(context); await page.waitForTimeout(1500);
  return {label, before, after, undone: [(await rows("people")).length, (await rows("lighting")).length, (await rows("equipment")).length]};
});
await part("draw second zone", async () => {await command(context, "draw-zone", {x: "20", y: "0", width: "3", depth: "3", height: "3", name: "Second"}); await page.waitForTimeout(1500); return (await rows("zones")).length;});
await part("hide and show", async () => {const all = await scene(); await pick(context, zone.key); await key("h"); const hidden = await scene(), said = await find("[^\\n]*hidden[^\\n]*"); await key("Shift+H"); return {all: all.meshes, hidden: hidden.meshes, said, shown: (await scene()).meshes};});
await part("isolate", async () => {await pick(context, zone.key); await key("i"); const alone = (await scene()).meshes; await key("Shift+H"); return {alone, shown: (await scene()).meshes};});
await part("plan and back", async () => {const before = await scene(); await key("Shift+P"); const plan = await scene(); await page.screenshot({path: work + "/mounted-plan.png"}); await key("Shift+O"); return {before: before.camera, plan: plan.camera, back: (await scene()).camera};});
await part("copy zones", async () => {const before = (await rows("zones")).length; await pick(context, zone.key); const ran = await command(context, "copy-zones", {dx: "0", dy: "12", dz: "0"}); await page.waitForTimeout(2500); const after = (await rows("zones")).length; if (after !== before) {await undo(context); await page.waitForTimeout(1500);} return {ran, before, after, undone: (await rows("zones")).length};});
await part("stack storeys", async () => {const before = (await rows("zones")).length; await pick(context, zone.key); const ran = await command(context, "stack-storeys", {count: "2"}); await page.waitForTimeout(2500); return {ran, before, after: (await rows("zones")).length};});
await part("findings", async () => {await deselect(context); const section = page.getByText(/Simulation limits/u).first(); if (!await section.count()) return "no section"; await section.click(); await page.waitForTimeout(900); return find("[^\\n]*(?:not simulated|ignored|approximated|Not yet used)[^\\n]*");});
await part("empty model", async () => {await page.getByText(/Demo|BESTEST 600/u).first().click(); await page.waitForTimeout(600); await page.getByRole("option", {name: "No example"}).first().click(); await page.waitForTimeout(3000); return find("No zones yet[^\\n]*|Draw zone|Load example|Import model");});
console.log("ERRORS", JSON.stringify(context.errors).slice(0, 900));
await browser.close(); server.close(); process.exit(0);
