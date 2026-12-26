/** ✏️ Every way of changing what exists, each with undo and redo, checked against the drawn document. usage: edit-phases-run.mjs <url> [count] [reload] (with reload, "paste-to-building" is the paste after a reload)
 * A change of shape is seen in the content hash of the object's geometry.
 * ONLY=gumball-move,label limits the operations, SKIP=group,menu-group leaves some out; a stopped editor is reported as CRASH and the next one starts fresh.
 * SHOT=<prefix> keeps a picture of every failed one. */
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
import { anchorDrawing } from "./drawn-points.mjs";
const [url, count = "1", mode] = process.argv.slice(2);
let browser, context, page;
const sleep = ms => new Promise(done => setTimeout(done, ms));
let logs = [];
/** A fresh context and page; a browser that died with the last row is started again. */
const renew = async () => {
  await context?.close().catch(() => {});
  if (!browser?.isConnected()) browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu", "--ignore-gpu-blocklist"] });
  context = await browser.newContext({ viewport: { width: 1400, height: 900 }, permissions: ["clipboard-read", "clipboard-write"] });
  page = anchorDrawing(await context.newPage());
  page.on("console", m => { if ((m.type() === "warning" || m.type() === "error") && !/^\s+at |^IO /.test(m.text())) logs.push(m.text().slice(0, 260)); });
  page.on("pageerror", e => logs.push("pageerror " + e.message));
  page.on("crash", () => logs.push("page crashed"));
};
/** Why the editor no longer answers, or null. */
const stopped = async () => {
  const trap = logs.find(line => /guest-panic|actor-trapped|page crashed/.test(line));
  if (trap) return trap.slice(0, 200);
  if (page.isClosed()) return "the page closed";
  return Promise.race([page.evaluate(sel => document.body.innerText.includes("The editor stopped") ? "The editor stopped" : /has not answered/.test(document.body.innerText) ? "a command has not answered" : document.querySelector(sel) ? null : "the Shape window is gone", shape).catch(e => e.message.slice(0, 120)), sleep(10000).then(() => "the page does not answer")]);
};
const shape = "#cad-play-shape .semio-world-3d-host";
const load = async () => { await page.waitForSelector(`${shape}[data-instances-json]`, { timeout: 200000 }); await sleep(5000); };
/** The document as the Shape window draws it: every object with its placement, name, colour and the extent of its geometry. */
const snap = (of = shape) => page.evaluate(sel => {
  const host = document.querySelector(sel);
  const meshes = new Map(JSON.parse(host.dataset.meshesJson ?? "[]").map(m => [m.id, m.content ?? null]));
  const round = v => Math.round(v * 1000) / 1000;
  return JSON.parse(host.dataset.instancesJson ?? "[]").map(i => {
    return { id: i.id, position: i.position.map(round), rotation: i.rotation.map(round), scale: i.scale.map(round), label: i.label, color: i.color, disabled: i.disabled, geometry: meshes.get(i.meshId) ?? null };
  }).sort((a, b) => a.id.localeCompare(b.id));
}, of);
const text = state => JSON.stringify(state);
const until = async (ok, ms = 8000, of) => { const start = Date.now(); for (;;) { const state = await snap(of); if (ok(state)) return state; if (Date.now() - start > ms) return null; await sleep(100); } };
const click = async (x, y, options) => { await page.mouse.click(x, y, options); await sleep(500); };
const notices = () => page.evaluate(() => [...document.querySelectorAll("[role=status],[role=alert]")].map(e => e.textContent).filter(t => t && !/^local only$|^Saved in this browser\.$|^Undo$|^Redo$/.test(t)).join(" | ").slice(0, 200));
const step = () => page.evaluate(() => document.querySelector("#cad-play-shape [data-slot='window-tool-step-text']")?.innerText ?? "-");
const settle = async () => { for (let k = 0; k < 3; k++) { await page.keyboard.press("Escape"); await sleep(150); } };
const search = async words => { await page.locator("#cad-play-shape").getByText("Search", { exact: true }).click(); await sleep(600); await page.keyboard.type(words, { delay: 90 }); await sleep(900); await page.keyboard.press("Enter"); await sleep(1200); };
/** Where the two test boxes are on screen; a reopened document is framed anew. */
let A = [95, 320], B = [215, 385];
const box = async (x, y) => { await page.keyboard.press("Shift+B"); await sleep(500); for (const [a, b] of [[x, y], [x + 55, y + 22], [x + 55, y - 40]]) await click(a, b); await sleep(800); };
/** Where each of these objects is on screen, read from what the pointer is over: a reopened document is framed anew, so
 * nothing fixed finds it. The middle of the points that hover an object is on it. */
const pointsOf = async ids => {
  const under = () => page.evaluate(async sel => {
    await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
    const host = document.querySelector(sel);
    return host.dataset.hoverPaintId || JSON.parse(host.dataset.selectionJson ?? "{}").hoverTarget?.id || "";
  }, shape);
  const hits = new Map(ids.map(id => [id, []]));
  for (let y = 84; y <= 428; y += 16) for (let x = 10; x <= 690; x += 16) {
    await page.mouse.move(x, y);
    const seen = await under();
    for (const id of ids) if (seen.includes(id)) hits.get(id).push([x, y]);
  }
  /* the sweep reads a hover that may still be the previous point's: the answer is checked again after it has settled */
  const found = [];
  for (const id of ids) {
    const own = hits.get(id), middle = [0, 1].map(axis => own.reduce((sum, point) => sum + point[axis], 0) / own.length);
    const near = own.sort((a, b) => Math.hypot(a[0] - middle[0], a[1] - middle[1]) - Math.hypot(b[0] - middle[0], b[1] - middle[1]));
    let held;
    for (const point of near.slice(0, 40)) {
      await page.mouse.move(...point); await sleep(350);
      if ((await under()).includes(id)) { held = point; break; }
    }
    if (!held) throw new Error("an object to click is nowhere under the settled pointer");
    found.push(held);
  }
  return found;
};
/** Draws a box and answers its id. */
const drawn = async (x, y) => {
  const before = new Set((await snap()).map(o => o.id));
  await box(x, y);
  const id = (await snap()).find(o => !before.has(o.id))?.id;
  if (!id) throw new Error("the box was not drawn");
  return id;
};
let C = [330, 335], framed;
const select = async (at = A) => { await settle(); await click(20, 250); await click(...at); await sleep(600); };
/** Opens the context menu and picks `name`, through whatever submenus hold it: rows that do not fit fold into "Actions". */
const context_ = async (name, at = A, ...subs) => {
  if (at) await select(at); else at = A;
  await page.mouse.click(...at, { button: "right" }); await sleep(800);
  const item = text => page.locator("[role^=menuitem]").filter({ hasText: text }).last();
  for (const sub of [/^\W*\d*\W*Actions/, ...subs]) {
    if (await page.locator("[role^=menuitem]").filter({ hasText: name }).count()) break;
    if (await item(sub).count()) { await item(sub).hover(); await sleep(700); }
  }
  await item(name).click({ timeout: 4000 }); await sleep(800);
};
const inspector = async () => { const tab = page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }); if (!await page.getByText("PLACEMENT", { exact: false }).first().isVisible().catch(() => false)) { await tab.click(); await sleep(800); } };
const row = async name => { await select(); await inspector(); const found = page.getByText(name, { exact: true }).last(); await found.scrollIntoViewIfNeeded(); return (await found.boundingBox()).y + 8; };
const field = async (id, value) => { await select(); await inspector(); const input = page.locator(`input[id$="${id}.input"]`).first(); await input.scrollIntoViewIfNeeded(); await input.click(); await input.fill(value); await input.press("Enter"); await sleep(1200); };
const closeInspector = async () => { if (await page.getByText("PLACEMENT", { exact: false }).first().isVisible().catch(() => false)) { await page.locator("[data-slot=panel-tab-button]").filter({ hasText: "Inspection" }).click(); await sleep(500); } };
const handle = async (kind, tries = 2) => {
  const hit = () => page.evaluate(sel => document.querySelector(sel).getAttribute("data-gumball-handle-hit"), shape);
  for (let y = 100; y <= 430; y += 8) for (let x = 20; x <= 690; x += 8) { await page.mouse.move(x, y); if (await hit() === kind) return [x, y]; }
  return null;
};
const gumball = async (kind, menu) => {
  await select();
  await page.locator("#cad-play-shape").getByText("Utilities", { exact: true }).click(); await sleep(500);
  await page.locator("#cad-play-shape").getByText("Dislocate", { exact: true }).click(); await sleep(1000);
  if (menu) { await page.mouse.click(...A, { button: "right" }); await sleep(600); await page.getByRole("menuitem", { name: menu }).click(); await sleep(1000); }
  const at = await handle(kind);
  if (!at) throw new Error(`no ${kind} handle on screen`);
  await page.mouse.move(...at); await page.mouse.down(); await page.mouse.move(at[0] + 45, at[1] + 20, { steps: 8 }); await sleep(200); await page.mouse.up(); await sleep(800);
};
const building = "#cad-play-building .semio-world-3d-host";
/** Copies the first box in the Shape window and pastes it into the Building window. */
const across = async () => {
  await select(); await page.keyboard.press("Meta+c"); await sleep(800);
  const before = (await snap(building)).length;
  await click(150, 700); await page.keyboard.press("Meta+v");
  for (let k = 0; k < 80 && (await snap(building)).length === before; k++) await sleep(100);
  if ((await snap(building)).length !== before + 1) throw new Error(`Building holds ${(await snap(building)).length} objects instead of ${before + 1}`);
};
const select3 = async () => { const third = await drawn(300, 330); await settle(); await click(20, 250); [C] = await pointsOf([third]); await select(); await page.keyboard.down("Shift"); await click(...B); await click(...C); await page.keyboard.up("Shift"); };
/** The model tree node the first box hangs on, as the inspection panel names it. */
const nodeOfFirst = async () => {
  await select(); await inspector();
  const shown = (await page.locator('[id$="object.node.select"]').first().innerText({ timeout: 5000 }).catch(() => "(no node row: is the editor alive?)")).trim();
  await closeInspector();
  return shown;
};
const group3 = async () => {
  await select3(); await page.keyboard.press("Meta+g"); await sleep(1500);
  const node = await nodeOfFirst();
  if (/none|keine|no node row/i.test(node)) throw new Error(`no group was made: the node row shows ${node}`);
};
const ungroup = async () => {
  await select(); await page.keyboard.press("Meta+Shift+g"); await sleep(1500);
  const node = await nodeOfFirst();
  if (!/none|keine/i.test(node)) throw new Error(`still grouped: the node row shows ${node}`);
};
const moveOne = async () => { await select(); await page.keyboard.press("ArrowRight"); await sleep(1200); };
/** Types one inspector field and commits it with Enter or by leaving it. */
const type = async (id, value, leave) => { await select(); await inspector(); const input = page.locator(`input[id$="${id}.input"]`).first(); await input.scrollIntoViewIfNeeded(); await input.click(); await input.fill(value); await input.press(leave ? "Tab" : "Enter"); await sleep(1500); };
const fields = [[".label", "Renamed"], [".shape.width", "1.3"], [".shape.depth", "0.9"], [".shape.height", "2.1"], [".origin.x", "2.5"], [".origin.y", "-4"], [".origin.z", "0.5"], [".orientation.x", "10"], [".orientation.y", "20"], [".orientation.z", "30"], [".scale.x", "1.5"], [".scale.y", "1.4"], [".scale.z", "1.2"]];
const operations = {
  ...Object.fromEntries(fields.flatMap(([id, value]) => [false, true].map(leave => [`field${id}-${leave ? "blur" : "enter"}`, { run: () => type(id, value, leave) }]))),
  "field.shape.width-comma": { run: () => type(".shape.width", "1,5 m") },
  "field.origin.x-comma": { run: () => type(".origin.x", "2,5", true) },
  "paste-to-building": { run: across, watch: building },
  "group-three": { run: group3, after: moveOne, moves: 3 },
  "ungroup-three": { run: async () => { await group3(); await ungroup(); }, after: moveOne, moves: 1 },
  "gumball-move": { run: () => gumball("moveX") },
  "gumball-rotate": { run: () => gumball("rotateZ") },
  "gumball-scale": { run: () => gumball("scaleX", /Scale Selection/) },
  "tool-scale": { run: async () => { await select(); await search("scale"); await page.keyboard.press("Enter"); await sleep(600); await click(150, 390); await page.keyboard.type("2"); await page.keyboard.press("Enter"); } },
  "arrow-move": { run: async () => { await select(); await page.keyboard.press("ArrowRight"); } },
  "typed-move": { run: async () => { await settle(); await search("move"); await click(...A); await page.keyboard.press("Enter"); await sleep(600); await click(150, 390); await click(190, 395); } },
  "inspector-colour": { run: async () => { await select(); await inspector(); await page.locator('input[id$="object.color.input"]').first().evaluate(input => { input.focus(); Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(input, "#ff8800"); input.dispatchEvent(new Event("input", { bubbles: true })); input.dispatchEvent(new Event("change", { bubbles: true })); }); await sleep(1500); } },
  "inspector-layer": { run: async () => { const y = await row("Layer"); await page.mouse.click(1225, y); await sleep(700); const option = page.getByRole("option").nth(1); if (!await option.count()) throw new Error("no layer to choose: " + (await page.getByRole("option").allInnerTexts()).join(",")); await option.click(); }, invisible: true },
  "inspector-hide": { run: async () => { const y = await row("Hidden"); await page.mouse.click(1291, y); } },
  "inspector-lock": { run: async () => { const y = await row("Locked"); await page.mouse.click(1291, y); } },
  "menu-hide": { run: () => context_(/Hide Selected/, A, /Visibility|Sichtbarkeit/) },
  "menu-lock": { run: () => context_(/Lock Selected/, A, /Visibility|Sichtbarkeit/) },
  "fillet": { run: async () => { await settle(); await search("fillet"); await click(A[0], A[1] - 20); await page.keyboard.press("Enter"); await sleep(800); await page.keyboard.type("0.1"); await sleep(600); await page.keyboard.press("Enter"); await sleep(1500); if (await step() !== "-") await page.keyboard.press("Enter"); } },
  "chamfer": { run: async () => { await settle(); await search("chamfer"); await click(A[0], A[1] - 20); await page.keyboard.press("Enter"); await sleep(800); await page.keyboard.type("0.1"); await sleep(600); await page.keyboard.press("Enter"); await sleep(1500); if (await step() !== "-") await page.keyboard.press("Enter"); } },
  "group": { run: async () => { await select(); await page.keyboard.down("Shift"); await click(...B); await page.keyboard.up("Shift"); await page.keyboard.press("Meta+g"); await sleep(1500); const node = await nodeOfFirst(); if (/none|keine|no node row/i.test(node)) throw new Error(`no group was made: the node row shows ${node}`); }, after: moveOne, moves: 2 },
  "ungroup": { run: async () => { await select(); await page.keyboard.down("Shift"); await click(...B); await page.keyboard.up("Shift"); await page.keyboard.press("Meta+g"); await sleep(1500); if (/none|keine|no node row/i.test(await nodeOfFirst())) throw new Error("no group was made"); await ungroup(); }, after: moveOne, moves: 1 },
  "menu-group": { run: async () => { await select3(); await context_(/(^|\d\s*)(Group|Gruppieren)(?!\s*and|\s*und)/, null, /Clipboard and groups|Zwischenablage und Gruppen/); await sleep(800); }, after: moveOne, moves: 3 },
  "duplicate": { run: () => context_(/Duplicate Object/) },
  "copy-paste": { run: async () => { await select(); await page.keyboard.press("Meta+c"); await sleep(800); await page.keyboard.press("Meta+v"); } },
  "delete-key": { run: async () => { await select(); await page.keyboard.press("Delete"); } },
  "delete-menu": { run: () => context_(/Delete Object/) },
  "polar-array": { run: async () => { await select(); await search("polar"); await click(...A); await page.keyboard.press("Enter"); await sleep(600); await click(160, 380); await sleep(400); await page.keyboard.type("4"); await page.keyboard.press("Enter"); await sleep(600); await page.keyboard.press("Enter"); } },
  "grid-array": { run: async () => { await select(); await search("grid"); await click(...A); await page.keyboard.press("Enter"); await sleep(600); await click(150, 390); await click(230, 400); await sleep(400); await page.keyboard.press("Enter"); await sleep(400); await page.keyboard.press("Enter"); } },
  "marquee-move": { run: async () => { await settle(); await click(20, 250); await page.keyboard.down("Shift"); await page.mouse.move(Math.max(A[0], B[0]) + 60, Math.max(A[1], B[1]) + 50); await page.mouse.down(); await page.mouse.move(Math.max(5, Math.min(A[0], B[0]) - 60), Math.min(A[1], B[1]) - 60, { steps: 10 }); await page.mouse.up(); await page.keyboard.up("Shift"); await sleep(1200); const selected = await page.evaluate(sel => JSON.parse(document.querySelector(sel).dataset.selectionJson).selectedIds.length, shape); if (selected < 2) throw new Error(`the marquee selected ${selected}`); await page.locator("#cad-play-shape").getByText("Utilities", { exact: true }).click(); await sleep(500); await page.locator("#cad-play-shape").getByText("Dislocate", { exact: true }).click(); await sleep(1000); const at = await handle("moveX"); if (!at) throw new Error("no moveX handle on screen"); await page.mouse.move(...at); await page.mouse.down(); await page.mouse.move(at[0] + 45, at[1] + 20, { steps: 8 }); await page.mouse.up(); } },
};
const wanted = process.env.ONLY?.split(","), skipped = process.env.SKIP?.split(",") ?? [];
const table = new Map();
const fresh = async () => {
  await page.goto(url); await load();
  const ids = [await drawn(...A), await drawn(...B)];
  if (mode === "reload") { await sleep(3000); await page.reload(); await load(); }
  await settle(); await click(20, 250); await sleep(1500);
  /* the same two boxes are framed the same way in every row: swept once, then only checked */
  if (mode !== "reload") return;
  if (!framed) framed = await pointsOf(ids);
  [A, B] = framed;
};
for (let round = 0; round < Number(count); round++) {
  A = [95, 320]; B = [215, 385];
  for (const [name, { run, moves, after, watch }] of Object.entries(operations)) {
    if ((wanted && !wanted.includes(name)) || skipped.includes(name)) continue;
    logs = [];
    await renew();
    let result = "";
    A = [95, 320]; B = [215, 385];
    try {
      await fresh();
      if (after) { await run(); await settle(); }
      const base = await snap(watch);
      logs = [];
      await (after ?? run)();
      const changed = await until(state => text(state) !== text(base), 8000, watch);
      if (!changed) result = `NOTHING CHANGED; step "${await step()}"; ${await notices()}; ${[...new Set(logs)].slice(-3).join(" ; ")}`;
      else {
        const what = changed.length !== base.length ? `objects ${base.length}→${changed.length}` : Object.keys(changed[0]).filter(k => text(changed.map(o => o[k])) !== text(base.map(o => o[k]))).join("+") + ` of ${changed.filter((o, i) => text(o) !== text(base[i])).length}`;
        if (moves && changed.filter((o, i) => text(o) !== text(base[i])).length !== moves) result = `WRONG: ${what}`;
        await closeInspector(); await settle();
        await page.keyboard.press("Meta+z");
        const undone = await until(state => text(state) === text(base), 8000, watch);
        await page.keyboard.press("Meta+Shift+z");
        const redone = undone && await until(state => text(state) === text(changed), 8000, watch);
        result ||= `${undone && redone ? "works" : "PARTLY"} (${what}; undo ${undone ? "ok" : "FAILS"}, redo ${redone ? "ok" : "FAILS"})${undone && redone ? "" : " " + await notices() + " " + [...new Set(logs)].slice(-2).join(" ; ")}`;
      }
    } catch (error) {
      result = `NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 120)}; ${await notices().catch(() => "")}; ${[...new Set(logs)].slice(-2).join(" ; ")}`;
    }
    const why = await stopped().catch(e => e.message);
    if (why) result = `CRASH: ${why} (the row said: ${result.slice(0, 80)})`;
    if (!result.startsWith("works") && process.env.SHOT) await page.screenshot({ path: `${process.env.SHOT}-${name}.png` }).catch(() => {});
    table.set(name, [...(table.get(name) ?? []), result]);
    console.log(`${name}: ${result}`);
  }
}
console.log(`\n== ${mode === "reload" ? "after a reload" : "fresh document"}: ${[...table.values()].filter(r => r.every(x => x.startsWith("works"))).length} of ${table.size} work`);
await browser.close();
