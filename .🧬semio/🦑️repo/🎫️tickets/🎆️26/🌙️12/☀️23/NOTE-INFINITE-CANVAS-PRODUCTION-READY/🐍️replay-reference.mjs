/** 🪞️ Old guest against new guest on the same stored records, so that a change of how a history is replayed cannot alter a note
 * unnoticed. Always through `🚦️browser-turn.sh`.
 * - `node 🐍️replay-reference.mjs mixed <record file>` builds a mixed history of about 200 edits and keeps its record.
 * - `node 🐍️replay-reference.mjs read <record file> <result file>` puts the record into the site `SEMIO_PROBE_URL`, loads it and
 *   writes everything it shows: every scene lane, the JSON export, the history panel, 10 undos and 10 redos.
 * - `node 🐍️replay-reference.mjs compare <result> <result>` says where two results differ. */
import { readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { journey, url, act, blocks, canonical, clearNote, deliver, drag, deselect, focusCanvas, insert, mod, persisted, ready, select, settled, spot, tool, until, utility, scene } from "./🐍️journey-lib.mjs";
import { exportAs } from "./🐍️journeys-shell.mjs";
import { exportFormats } from "./🐍️export-checks.mjs";
import { dump, restore } from "./🐍️kept-records.mjs";

const [mode, ...files] = process.argv.slice(2);

const strip = (value) => (typeof value === "string" ? value.replace(/\d+ ?(s|sec|seconds?|min|minutes?|h|hours?) ago|just now|\d{1,2}:\d{2}(:\d{2})?( ?[AP]M)?/giu, "#") : value);

const lanes = (page) => page.evaluate(() => {
  const found = {};
  for (const surface of document.querySelectorAll("[data-surface-id]")) {
    const id = surface.getAttribute("data-surface-id");
    let container = surface, key;
    while (container && !(key = Object.keys(container).find((name) => name.startsWith("__reactContainer$")))) container = container.parentElement;
    if (!container) continue;
    const stack = [container[key].stateNode.current];
    while (stack.length) {
      const fiber = stack.pop();
      const node = fiber.memoizedProps?.node;
      if (node?.inkCanvas && node.surfaceId === id) {
        found[id.replace(/[0-9a-f-]{36}/gu, "#")] = Object.fromEntries(Object.entries(node.inkCanvas).filter(([name]) => name.endsWith("Json") && !/camera|presence|viewport/iu.test(name)));
        break;
      }
      if (fiber.sibling) stack.push(fiber.sibling);
      if (fiber.child) stack.push(fiber.child);
    }
  }
  return found;
});

async function read(record, result) {
  const kept = JSON.parse(readFileSync(record, "utf8"));
  await journey("replay-reference-read", async (page, { check, out }) => {
    await page.goto(new URL("favicon.svg", url).href);
    await restore(page, kept);
    const started = Date.now();
    await page.goto(url, { waitUntil: "domcontentloaded" });
    await ready(page, 900000);
    await until(page, (all) => all.length >= kept.blocks, 900000);
    await settled(page, 3000, 300000);
    const shown = { loadMs: Date.now() - started, blocks: (await blocks(page)).length };
    const content = { lanes: await lanes(page), document: await canonical(page) };
    content.export = strip((await exportAs(page, exportFormats().find((format) => format.id === "json"), "en", out)).bytes.toString("utf8"));
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: /^History/u }).or(page.getByRole("tab", { name: /^History/u })).first().click({ timeout: 8000 }).catch(() => {});
    await page.waitForTimeout(3000);
    content.history = strip(await page.locator('[id*="history" i]').allInnerTexts().then((texts) => texts.join("\n")));
    await focusCanvas(page);
    const walk = async (key) => {
      const states = [];
      for (let step = 0; step < 10; step += 1) {
        await page.keyboard.press(key);
        await page.waitForTimeout(800);
        states.push(await settled(page, 2500, 300000));
      }
      return states;
    };
    content.undos = await walk(`${mod}+z`);
    content.redos = await walk(`${mod}+Shift+z`);
    writeFileSync(result, JSON.stringify(content, null, 1));
    check("the record is read and written out", shown.blocks >= kept.blocks, { ...shown, expected: kept.blocks, lanes: Object.keys(content.lanes).length, exportBytes: content.export.length, historyCharacters: content.history.length, distinctUndoStates: new Set(content.undos).size });
    check("redo brings back what was loaded", content.redos.at(-1) === content.document);
    check("undo changes the note", new Set(content.undos).size > 1, { distinct: new Set(content.undos).size });
  });
}

async function mixed(record) {
  await journey("replay-reference-mixed", async (page, { check, out }) => {
    const done = [];
    const step = async (name, run) => {
      try {
        await run();
        await page.waitForTimeout(500);
        done.push(name);
      } catch (error) {
        console.log("step not done:", name, String(error.message).slice(0, 160));
        await page.keyboard.press("Escape");
      }
    };
    const press = async (key, times) => {
      for (let index = 0; index < times; index += 1) {
        await page.keyboard.press(key);
        await page.waitForTimeout(450);
      }
    };
    await clearNote(page);
    for (let index = 0; index < 8; index += 1) await step(`text ${index}`, async () => {
      const had = (await blocks(page)).length;
      await deliver(page, "paste", { strings: { "text/plain": `Paragraph ${index}: kept words` } });
      await until(page, (all) => all.length > had, 30000);
    });
    let list, table, sticky;
    await step("checklist", async () => (list = await insert(page, "note.checklist", await spot(page, 0.6, 0.3))));
    await step("table", async () => (table = await insert(page, "table", await spot(page, 0.3, 0.6))));
    await step("sticky", async () => (sticky = await insert(page, "note.sticky", await spot(page, 0.75, 0.7))));
    await step("moves", async () => {
      await select(page, sticky.id);
      await focusCanvas(page);
      await press("ArrowRight", 30);
      await press("ArrowDown", 20);
    });
    await step("undo and redo", async () => {
      await press(`${mod}+z`, 12);
      await press(`${mod}+Shift+z`, 7);
    });
    await step("table cells", async () => {
      await deselect(page);
      const box = await page.locator(`[data-ink-block-id="${table.id}"]`).first().boundingBox();
      await page.mouse.dblclick(box.x + box.width / table.columns.length / 2, box.y + (box.height / (table.rows.length + 1)) * 1.5);
      await page.locator("#ink-table-cell-editor").waitFor({ timeout: 8000 });
      for (let cell = 0; cell < 8; cell += 1) {
        await page.keyboard.type(`c${cell}`, { delay: 80 });
        await page.keyboard.press("Tab");
      }
      await page.keyboard.press("Escape");
      await page.keyboard.press("Escape");
    });
    await step("table row and column", async () => {
      const cell = await page.locator(`[data-ink-block-id="${table.id}"] tbody tr`).first().locator("td").first().boundingBox();
      for (const id of ["addRow", "addColumn", "removeRow"]) {
        await page.mouse.click(cell.x + 10, cell.y + 8);
        await (await tool(page, id)).click();
        await page.waitForTimeout(800);
      }
    });
    await step("checklist tasks", async () => {
      await deselect(page);
      for (const text of ["one", "two", "three"]) {
        const input = page.locator(`[data-ink-block-id="${list.id}"] input`).last();
        await input.fill(text);
        await input.press("Enter");
        await page.waitForTimeout(800);
      }
      await page.locator(`[data-ink-block-id="${list.id}"] [role="checkbox"], [data-ink-block-id="${list.id}"] input[type="checkbox"]`).first().click({ timeout: 5000 });
    });
    await step("group and ungroup", async () => {
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.waitForTimeout(1200);
      await press(`${mod}+g`, 1);
      await press("ArrowRight", 10);
      await press(`${mod}+Shift+g`, 1);
      await press(`${mod}+g`, 1);
    });
    await step("check-in", async () => {
      await page.getByRole("button", { name: /^History/u }).first().click({ timeout: 8000 });
      await page.getByRole("button", { name: /check.?in|checkpoint/iu }).first().click({ timeout: 8000 });
      await page.waitForTimeout(1500);
    });
    await step("deletions", async () => {
      await deselect(page);
      for (let index = 0; index < 3; index += 1) {
        const all = await blocks(page);
        await select(page, all.find((block) => block.kind === "text" && !block.children).id);
        await press("Delete", 1);
      }
    });
    await step("pencil", async () => {
      await utility(page, "Pencil", "Stift");
      for (let stroke = 0; stroke < 6; stroke += 1) await drag(page, await spot(page, 0.15 + stroke * 0.1, 0.82), await spot(page, 0.2 + stroke * 0.1, 0.9), { steps: 8 });
      await utility(page, "Direct", "Direkt");
    });
    await step("sample over the content", async () => {
      await page.getByRole("button", { name: /No example|Kein Beispiel/u }).first().click({ timeout: 8000 });
      await page.getByRole("option").nth(1).or(page.getByRole("menuitem").nth(1)).first().click({ timeout: 8000 });
      await page.waitForTimeout(4000);
    });
    await step("edits on the sample", async () => {
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.waitForTimeout(1200);
      await press("ArrowRight", 30);
      await press(`${mod}+z`, 5);
      await press(`${mod}+Shift+z`, 3);
    });
    await settled(page, 3000, 120000);
    await persisted(page, "", 120000);
    writeFileSync(record, JSON.stringify({ ...(await dump(page)), blocks: (await blocks(page)).length, wanted: await canonical(page) }));
    check("a mixed history is kept", done.length >= 10, { steps: done, blocks: (await blocks(page)).length });
  });
}

/** 👥️ Two tabs on one note edit the same blocks, one deletes a block while the other moves it, and one undoes: a history
 * with operations that no longer apply when it is replayed. */
async function tabs(record) {
  await journey("replay-reference-tabs", async (first, { check, open, context }) => {
    await clearNote(first);
    for (let index = 0; index < 4; index += 1) {
      const had = (await blocks(first)).length;
      await deliver(first, "paste", { strings: { "text/plain": `Shared ${index}` } });
      await until(first, (all) => all.length > had, 30000);
    }
    await persisted(first, "", 60000);
    const second = await context.newPage();
    await second.goto(url, { waitUntil: "domcontentloaded" });
    await ready(second);
    const shared = await until(second, (all) => all.length >= 4, 60000);
    check("the second tab shows the same note", shared.length >= 4, shared.length);
    const move = async (page, id, times, key) => {
      await page.bringToFront();
      await select(page, id);
      await focusCanvas(page);
      for (let index = 0; index < times; index += 1) {
        await page.keyboard.press(key);
        await page.waitForTimeout(450);
      }
    };
    const [a, b, c] = shared.map((block) => block.id);
    for (let round = 0; round < 3; round += 1) {
      await move(first, a, 4, "ArrowRight");
      await move(second, a, 4, "ArrowDown");
    }
    for (const id of [b, c]) {
      await second.bringToFront();
      await select(second, id);
      await focusCanvas(second);
      await first.bringToFront();
      await select(first, id);
      await focusCanvas(first);
      await Promise.all([first.keyboard.press("Delete"), second.keyboard.press("ArrowRight")]);
      await second.keyboard.press("ArrowDown");
      await second.waitForTimeout(2000);
    }
    await second.bringToFront();
    await focusCanvas(second);
    for (let step = 0; step < 3; step += 1) {
      await second.keyboard.press(`${mod}+z`);
      await second.waitForTimeout(1500);
    }
    await first.waitForTimeout(8000);
    await first.bringToFront();
    await settled(first, 3000, 120000);
    await persisted(first, "", 120000);
    writeFileSync(record, JSON.stringify({ ...(await dump(first)), blocks: (await blocks(first)).length, wanted: await canonical(first) }));
    check("both tabs end with the same note", (await canonical(first)) === (await canonical(second)));
  });
}

function compare(left, right) {
  const [a, b] = [left, right].map((file) => JSON.parse(readFileSync(file, "utf8")));
  let differences = 0;
  const walk = (x, y, path) => {
    if (x === y || differences > 20) return;
    if (typeof x === "object" && typeof y === "object" && x && y) for (const key of new Set([...Object.keys(x), ...Object.keys(y)])) walk(x[key], y[key], `${path}.${key}`);
    else {
      differences += 1;
      let at = 0;
      while (typeof x === "string" && typeof y === "string" && x[at] === y[at]) at += 1;
      console.log("differs", path, "at", at, String(x).slice(Math.max(0, at - 40), at + 80), "|", String(y).slice(Math.max(0, at - 40), at + 80));
    }
  };
  walk(a, b, "");
  console.log(differences === 0 ? "EQUAL" : `${differences} differences`);
  process.exitCode = differences === 0 ? 0 : 1;
}

if (mode === "compare") compare(...files);
else if (mode === "read") await read(...files);
else if (mode === "mixed") await mixed(...files);
else if (mode === "tabs") await tabs(...files);
else throw new Error(`unknown mode: ${mode} (mixed, tabs, read, compare) ${dirname(import.meta.filename)}`);
