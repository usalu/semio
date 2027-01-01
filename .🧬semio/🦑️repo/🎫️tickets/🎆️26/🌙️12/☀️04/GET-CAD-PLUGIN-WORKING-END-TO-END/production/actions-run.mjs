/** 🧭️ Every entry of the menus, the context menu of one object and the Shape window's Actions panel, each once on its own document with one box selected:
 * it does something or says something; never silent, never a stop. The entries are read from the page.
 * EXPECT=1 runs the entries whose effect is named below, with two boxes and SELECT=0|1|2 of them selected, and checks that effect:
 * "changes the page or says something" is too weak for them.
 * usage: actions-run.mjs <url>   ONLY/SKIP=<entry paths, as printed>; LIST=1 only lists; FROM=<n> starts at the n-th listed entry (from 0); PART=2/3 runs every third entry from the second, to split a run; SHOT=<prefix> */
import { expectedOf } from "./expected-effects.mjs";
import { check, close, session, shape, sleep, text } from "./checks-lib.mjs";
import requiredActions from "./cad-action-inventory.instances.json" with { type: "json" };
import keyboardContract from "./cad-action-keyboard.instances.json" with { type: "json" };
import { witnessActionKeyboard } from "./cad-action-keyboard.mjs";

const url = process.argv[2];
const A = [95, 320], B = [215, 385];
const EXPECT = !!process.env.EXPECT, SELECT = Number(process.env.SELECT ?? 1);
const MENUS = process.env.PANEL ? [] : ["File", "Edit", "View", "Create", "Actions", "Window", "Help", "context"];
const prepare = async s => {
  await s.open();
  await s.box(...A);
  if (EXPECT) await s.box(...B);
  await s.settle(); await s.click(20, 250);
  if (!EXPECT || SELECT > 0) await s.click(...A);
  if (EXPECT && SELECT > 1) { await s.page.keyboard.down("Shift"); await s.click(...B); await s.page.keyboard.up("Shift"); }
  await sleep(800);
};
const facts = async s => {
  const objects = await s.snap();
  const page = await s.page.evaluate(sel => {
    const host = document.querySelector(sel), selection = JSON.parse(host.dataset.selectionJson ?? "{}");
    return { camera: host.dataset.cameraJson ?? "", sun: host.dataset.sunJson ?? "", shading: String(selection.shading) + selection.showEdges, view: JSON.stringify([selection.shading, selection.showEdges, selection.selectionMode, selection.componentIds, host.dataset.meshesJson?.length, host.dataset.instancesJson?.length, selection.pickFilter]),
      words: document.body.innerText.replace(/\d+ s\b/g, ""), dialogs: document.querySelectorAll("[role=dialog],[role=alertdialog]").length, fields: document.querySelectorAll("input,select,textarea").length };
  }, shape);
  return { count: objects.length, locked: objects.filter(o => o.disabled).length, selected: (await s.selected()).length, objects: text(objects), step: await s.step(), ...page };
};
const rows = s => s.page.evaluate(() => [...document.querySelectorAll("[role^=menuitem]")].filter(e => !/^ui\.menuBar\./.test(e.id) && e.getBoundingClientRect().width).map(e => ({ name: e.innerText.split("\n").filter(line => !/^\d$|[⌘⌥⇧⌦›]|^(mod|control|meta|alt|shift)\+|^delete,backspace$|^escape$/.test(line)).join(" ").replace(/^\d\s+/, "").trim(), sub: !!e.getAttribute("aria-haspopup"), off: e.getAttribute("aria-disabled") === "true" })));
/** The entry of that name and no other whose text contains it: «Lock Selected» is not «Unlock Selected». */
const named = name => new RegExp(`(?<![\\p{L}])${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(?![\\p{L}])`, "u");
const row = (s, name) => s.page.locator("[role^=menuitem]").filter({ hasText: named(name) }).last();
const openRoot = async (s, root) => {
  if (root === "context") await s.page.mouse.click(...A, { button: "right" });
  else await s.page.getByText(root, { exact: true }).first().click();
  await sleep(800);
};
/** Walks a menu and its submenus and answers every entry that acts, as a path of names. */
const walk = async (s, root, path = [], seen = new Set()) => {
  const found = [];
  await openRoot(s, root);
  for (const name of path) { await row(s, name).hover(); await sleep(600); }
  const here = (await rows(s)).filter(r => r.name && !seen.has(r.name));
  here.forEach(r => seen.add(r.name));
  await s.page.keyboard.press("Escape"); await s.page.keyboard.press("Escape"); await sleep(300);
  if (root === "context") { await s.click(20, 250); await s.click(...A); }
  for (const r of here) {
    if (r.sub && path.length < 2) found.push(...await walk(s, root, [...path, r.name], seen));
    else if (!r.sub) found.push({ root, path: [...path, r.name], off: r.off });
  }
  return found;
};
const panel = async s => {
  const overlay = s.page.locator('#cad-play-shape:visible [data-slot="window-engagement-overlay"]:visible');
  const actions = overlay.locator('[data-slot="window-action-pane"]');
  if (!await actions.isVisible()) await overlay.locator('[data-slot="window-pane-chrome-toggle"]').first().click();
  await actions.locator("[title]:visible").first().waitFor();
  return actions;
};
const panelRows = async s => (await panel(s)).locator('[role="treeitem"]:not([data-tree-row-kind="section"]):visible').evaluateAll(nodes =>
  nodes.map(node => ({
    id: node.id,
    name: node.querySelector("[title] > span")?.textContent?.trim(),
    off: node.getAttribute("aria-disabled") === "true",
    reason: node.querySelector("[aria-description]")?.getAttribute("aria-description"),
  })).filter(item => item.id && item.name),
);
/** Everything a person could see change: the document, the selection, the windows' state, the words on the page, the dialogs. */
const sight = s => s.page.evaluate(() => JSON.stringify({
  hosts: [...document.querySelectorAll(".semio-world-3d-host")].map(h => [...h.attributes].filter(a => a.name.startsWith("data-") && !/hover|tool-run|interaction/.test(a.name)).map(a => a.value)),
  words: document.body.innerText.replace(/\d+ s\b/g, ""),
  dialogs: document.querySelectorAll("[role=dialog],[role=alertdialog]").length,
  fields: document.querySelectorAll("input,select,textarea").length,
  theme: document.documentElement.className + document.body.className,
  full: !!document.fullscreenElement,
}));

const lister = await session(url);
await prepare(lister);
const entries = [];
for (const root of MENUS) entries.push(...await walk(lister, root).catch(e => (console.log(`listing ${root} failed: ${e.message.split("\n")[0]}`), [])));
await lister.settle(); await lister.click(20, 250); await lister.click(...A);
const catalog = await panelRows(lister);
for (const item of catalog) entries.push({ root: "panel", path: [item.name], ...item });
if (process.env.PANEL && process.env.LIST) {
  const missing = requiredActions.filter(name => !catalog.some(row => row.name === name));
  const distinct = new Set(catalog.map(row => row.id));
  const unexplained = catalog.filter(row => row.off && !row.reason);
  if (missing.length || distinct.size !== catalog.length || unexplained.length) {
    await close();
    throw Error("Incomplete CAD Actions inventory: " + JSON.stringify({ missing, duplicateIds: catalog.length - distinct.size, unexplained }));
  }
  if (process.env.CAD_ACTION_INTERACTION_WITNESS === "1") {
    try { await witnessActionKeyboard(lister, keyboardContract); }
    catch (error) { await lister.close(); await close(); throw error; }
  }
}
await lister.close();
console.log(`${entries.length} entries: ${[...MENUS, "panel"].map(root => `${root} ${entries.filter(e => e.root === root).length}`).join(", ")}`);
if (process.env.LIST) { console.log(entries.map(e => [e.root, ...e.path].join(" > ") + (e.off ? " (disabled)" : "")).join("\n")); await close(); process.exit(0); }

/** One context for the whole run, replaced when the browser behind it is gone. */
let warm;
const kept = async () => {
  /* a context whose browser or pages are gone takes no new tab: probe it and start over */
  const alive = warm?.context.browser()?.isConnected() && await warm.context.newPage().then(page => page.close().then(() => true), () => false);
  if (!alive) warm = await session(url);
  return warm.context;
};
const [from, every] = (process.env.PART ?? "1/1").split("/").map(Number);
const tally = {};
for (const [at, entry] of entries.entries()) {
  if (at < Number(process.env.FROM ?? 0) || at % every !== from - 1) continue;
  const name = [entry.root, ...entry.path].join(" > ");
  const expected = EXPECT ? expectedOf(entry.path.at(-1)) : null;
  if (EXPECT && !expected) { console.log(`${name}: FAILS: no expected effect is named for this entry`); continue; }
  if (entry.off) { console.log(`${name}: disabled in the menu (not run)`); continue; }
  await check(url, name, async s => {
    await prepare(s);
    let download = false, chooser = false, popup = false;
    s.page.on("download", () => (download = true));
    s.page.on("filechooser", () => (chooser = true));
    s.page.on("popup", () => (popup = true));
    if (entry.root === "panel") await panel(s);
    else { await openRoot(s, entry.root); for (const sub of entry.path.slice(0, -1)) { await row(s, sub).hover(); await sleep(600); } }
    await s.said(); s.logs.length = 0;
    const held = expected ? await facts(s) : null;
    const before = await sight(s);
    if (entry.root === "panel") await (await panel(s)).locator(`[role="treeitem"][id=${JSON.stringify(entry.id)}]`).click({ timeout: 8000 });
    else await row(s, entry.path.at(-1)).click({ timeout: 8000 });
    for (let waited = 0; waited < 3000 && !download && !chooser && !popup && (await sight(s).catch(() => "gone")) === before; waited += 250) await sleep(250);
    await sleep(expected ? 2500 : 700);
    const said = await s.said(), after = await sight(s).catch(() => "gone");
    const what = [said && `says "${said.slice(0, 100)}"`, download && "downloads", chooser && "asks for a file", popup && "opens a page", after !== before && "changes the page"].filter(Boolean).join(", ");
    if (expected) {
      const n = held.selected, wrong = expected[2](held, await facts(s), said, n, { download, chooser, popup });
      tally[wrong ? "wrong" : "ok"] = (tally[wrong ? "wrong" : "ok"] ?? 0) + 1;
      return wrong ? `FAILS (${n} selected): ${wrong}; said: ${said.slice(0, 100) || "nothing"}` : `ok (${n} selected)`;
    }
    const result = what ? `ok (${what})` : `FAILS: SILENT; ${[...new Set(s.logs)].slice(-2).join(" ; ")}`;
    tally[what ? "ok" : "silent"] = (tally[what ? "ok" : "silent"] ?? 0) + 1;
    return result;
  }, kept);
}
console.log(`== ${text(tally)}`);
await close();
