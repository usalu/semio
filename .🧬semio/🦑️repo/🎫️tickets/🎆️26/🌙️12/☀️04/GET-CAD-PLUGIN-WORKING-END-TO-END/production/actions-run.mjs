/** 🧭️ Every entry of the menus, the context menu of one object and the Shape window's Actions panel, each once on its own document with one box selected:
 * it does something or says something; never silent, never a stop. The entries are read from the page.
 * usage: actions-run.mjs <url>   ONLY/SKIP=<entry paths, as printed>; LIST=1 only lists; FROM=<n> starts at the n-th; PART=2/3 runs every third entry from the second, to split a run; SHOT=<prefix> */
import { check, close, session, shape, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
const A = [95, 320];
const MENUS = ["File", "Edit", "View", "Create", "Actions", "Window", "Help"];
const prepare = async s => {
  await s.open();
  await s.box(...A);
  await s.settle(); await s.click(20, 250); await s.click(...A); await sleep(800);
};
const rows = s => s.page.evaluate(() => [...document.querySelectorAll("[role^=menuitem]")].filter(e => !/^ui\.menuBar\./.test(e.id) && e.getBoundingClientRect().width).map(e => ({ name: e.innerText.split("\n").filter(line => !/^\d$|[⌘⌥⇧⌦›]|^(mod|control|meta|alt|shift)\+|^delete,backspace$|^escape$/.test(line)).join(" ").replace(/^\d\s+/, "").trim(), sub: !!e.getAttribute("aria-haspopup"), off: e.getAttribute("aria-disabled") === "true" })));
const row = (s, name) => s.page.locator("[role^=menuitem]").filter({ hasText: name }).last();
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
  const search = s.page.locator("#cad-play-shape").getByPlaceholder("Search entries");
  if (!await search.isVisible().catch(() => false)) await s.page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
  await sleep(600);
};
const panelButtons = async s => {
  await panel(s);
  return s.page.evaluate(() => [...new Set([...document.querySelectorAll("#cad-play-shape button")].filter(b => b.getBoundingClientRect().width).map(b => b.innerText.split("\n").filter(line => !/[⌘⌥⇧⌦]/.test(line)).join(" ").trim()).filter(t => t && !/^(XY|XZ|YZ|Actions|Search|Utilities|Projection|Window Options|DRAW|EDIT|TRANSFORM|MEASURE|VIEW)$/i.test(t)))]);
};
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
for (const root of [...MENUS, "context"]) entries.push(...await walk(lister, root).catch(e => (console.log(`listing ${root} failed: ${e.message.split("\n")[0]}`), [])));
await lister.settle(); await lister.click(20, 250); await lister.click(...A);
for (const name of await panelButtons(lister)) entries.push({ root: "panel", path: [name] });
await lister.close();
console.log(`${entries.length} entries: ${[...MENUS, "context", "panel"].map(root => `${root} ${entries.filter(e => e.root === root).length}`).join(", ")}`);
if (process.env.LIST) { console.log(entries.map(e => [e.root, ...e.path].join(" > ") + (e.off ? " (disabled)" : "")).join("\n")); await close(); process.exit(0); }

/** One context for the whole run, replaced when the browser behind it is gone. */
let warm;
const kept = async () => {
  if (!warm?.context.browser()?.isConnected()) warm = await session(url);
  return warm.context;
};
const [from, every] = (process.env.PART ?? "1/1").split("/").map(Number);
const tally = {};
for (const [at, entry] of entries.entries()) {
  if (at < Number(process.env.FROM ?? 0) || at % every !== from - 1) continue;
  const name = [entry.root, ...entry.path].join(" > ");
  if (entry.off) { console.log(`${name}: disabled in the menu (not run)`); continue; }
  await check(url, name, async s => {
    await prepare(s);
    let download = false, chooser = false, popup = false;
    s.page.on("download", () => (download = true));
    s.page.on("filechooser", () => (chooser = true));
    s.context.on("page", () => (popup = true));
    if (entry.root === "panel") await panel(s);
    else { await openRoot(s, entry.root); for (const sub of entry.path.slice(0, -1)) { await row(s, sub).hover(); await sleep(600); } }
    await s.said(); s.logs.length = 0;
    const before = await sight(s);
    if (entry.root === "panel") await s.page.locator("#cad-play-shape button").filter({ hasText: entry.path[0] }).first().click({ timeout: 8000 });
    else await row(s, entry.path.at(-1)).click({ timeout: 8000 });
    for (let waited = 0; waited < 3000 && !download && !chooser && !popup && (await sight(s).catch(() => "gone")) === before; waited += 250) await sleep(250);
    await sleep(700);
    const said = await s.said(), after = await sight(s).catch(() => "gone");
    const what = [said && `says "${said.slice(0, 100)}"`, download && "downloads", chooser && "asks for a file", popup && "opens a page", after !== before && "changes the page"].filter(Boolean).join(", ");
    const result = what ? `ok (${what})` : `FAILS: SILENT; ${[...new Set(s.logs)].slice(-2).join(" ; ")}`;
    tally[what ? "ok" : "silent"] = (tally[what ? "ok" : "silent"] ?? 0) + 1;
    return result;
  }, kept);
}
console.log(`== ${text(tally)}`);
await close();
