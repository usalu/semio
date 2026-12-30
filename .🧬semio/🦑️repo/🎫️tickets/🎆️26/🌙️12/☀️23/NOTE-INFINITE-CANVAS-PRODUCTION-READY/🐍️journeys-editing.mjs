/** ✏️ Editing journeys of the built note site: every kind inserted and edited through its own regions, inspector, arrange,
 * text, tables, images, math, pencil, undo and redo, clipboard and find. Each journey starts from a note emptied by hand. */
import { PNG } from "pngjs";
import { blockBox, blockElement, blocks, byId, canonical, canvasBox, canvasSelector, centre, clearNote, deliver, deselect, drag, focusCanvas, fresh, insert, inspect, mod, openInsert, openInspector, plain, scene, select, settled, spot, state, until, utility, tool } from "./🐍️journey-lib.mjs";

export const PIXELS = (() => {
  const picture = new PNG({ width: 64, height: 48 });
  for (let at = 0; at < picture.data.length; at += 4) picture.data.set([at % 256, 80, 200, 255], at);
  return PNG.sync.write(picture);
})();

export const WIDGETS = ["sticky", "shape", "connector", "frame", "checklist", "code", "bookmark", "file", "media", "kanban", "chart", "poll", "timer"].map((name) => `note.${name}`);
export const KINDS = ["text", "image", "table", "math", ...WIDGETS];

const region = (page, id, name) => blockElement(page, id).locator(`[data-ink-region="${name}"]`).first();
const regions = (page, id, prefix) => blockElement(page, id).locator(`[data-ink-region^="${prefix}"]`).evaluateAll((elements) => [...new Set(elements.map((element) => element.dataset.inkRegion))]);

/** ⌨️ Fills the preview field behind a region the way a person does: click, type, Enter. */
async function field(page, id, name, value, commit = "Enter") {
  await region(page, id, name).click();
  const editor = blockElement(page, id).locator("input[data-ink-editor-overlay], textarea[data-ink-editor-overlay]").first();
  await editor.waitFor({ timeout: 5000 });
  await editor.fill(value);
  await editor.press(commit);
  await settled(page);
}

const current = async (page, id) => byId(await blocks(page), id);

async function changes(page, check, label, id, run, predicate) {
  await run();
  const block = byId(await until(page, (all) => predicate(byId(all, id)), 6000), id);
  check(label, Boolean(block) && predicate(block), block && (block.state ?? block));
  return block;
}

async function freshWidget(page, check, id, at = [0.5, 0.45]) {
  await clearNote(page);
  const block = await insert(page, id, await spot(page, ...at));
  check(`${id} is inserted through the insert menu`, block?.widget === id, block && { kind: block.kind, widget: block.widget });
  return block;
}

/** 🎨️ Sets one widget option through its inspector row. */
async function option(page, id, value, index = 0) {
  await openInspector(page);
  const control = page.locator(`[id$="note-inspector.option.${id}.input"]`).first();
  await control.click({ timeout: 8000 });
  if (value !== undefined) await page.getByRole("option", { name: value }).nth(index).click();
  await settled(page);
}

async function type(page, words) {
  await page.keyboard.type(words);
  await page.keyboard.press(`${mod}+Enter`);
  await settled(page);
}

async function textBlock(page, at, words) {
  const before = await blocks(page);
  const place = await openInsert(page, at);
  await page.locator('[data-ink-insert="text"]').click();
  if (place) await page.mouse.click(at.x, at.y);
  await page.locator(`${canvasSelector} [contenteditable=true]`).waitFor({ timeout: 8000 });
  await type(page, words);
  return fresh(before, await until(page, (all) => all.length > before.length))[0];
}

async function chooseFile(page, run, file) {
  const chooser = page.waitForEvent("filechooser", { timeout: 6000 });
  await run();
  await (await chooser).setFiles(file);
}

const widgetPreviewSelectors = {
  "note.sticky": ['[data-ink-region="text"]'],
  "note.shape": ['[data-ink-preview] svg path[d]:not([d=""])', '[data-ink-region="text"]'],
  "note.connector": ['path[stroke="transparent"][d]:not([d=""])'],
  "note.frame": ['[data-ink-region="title"]'],
  "note.checklist": ['[data-ink-region="title"]', '[data-ink-region="new"]'],
  "note.code": ['[data-ink-region="language"]', '[data-ink-region="source"]'],
  "note.bookmark": ['[data-ink-region="title"]', '[data-ink-region="url"]'],
  "note.kanban": ['[data-ink-region^="columnTitle:"]', 'button[data-ink-region="addColumn"]'],
  "note.chart": ['[data-ink-region="title"]', 'button[data-ink-region="add"]'],
  "note.poll": ['[data-ink-region="question"]', '[data-ink-region="new"]'],
  "note.timer": ['[role="timer"]', 'button[data-ink-region="start"]'],
};

async function catalogPreview(page, block, kind) {
  const within = blockElement(page, block.id);
  const pictures = kind === "image";
  const selectors = widgetPreviewSelectors[kind] ?? {
    image: ["img"],
    table: ["thead th", "tbody td"],
    math: [".ink-math .katex-html"],
  }[kind];
  const visible = selectors?.map((selector) => within.locator(selector).first()) ?? [{
    text: within.getByText("typed", { exact: true }),
    "note.file": within.getByText(/^(No file|Keine Datei)$/u),
    "note.media": within.getByText(/^(No audio or video|Kein Audio oder Video)$/u),
  }[kind]];
  for (const element of visible) {
    if (!element || !(await element.waitFor({ state: "visible", timeout: 4000 }).then(() => true, () => false))) return false;
  }
  if (pictures) return visible[0].evaluate((image) => image.decode().then(() => image.naturalWidth === 64 && image.naturalHeight === 48, () => false));
  return true;
}

export const editing = {
  async "insert-every-kind"(page, { check, shot }) {
    await clearNote(page);
    await openInsert(page, await spot(page, 0.5, 0.5));
    const offered = await page.locator('[role="menu"] [data-ink-insert]').evaluateAll((items) => items.map((item) => item.dataset.inkInsert));
    check("the insert menu offers every kind", KINDS.every((kind) => offered.includes(kind)), { missing: KINDS.filter((kind) => !offered.includes(kind)), offered });
    await page.keyboard.press("Escape");
    for (const kind of KINDS) {
      await clearNote(page);
      const at = await spot(page, 0.25, 0.27);
      const before = await blocks(page);
      const place = await openInsert(page, at);
      const picker = kind === "image" ? page.waitForEvent("filechooser", { timeout: 6000 }).catch(() => null) : null;
      await page.locator(`[data-ink-insert="${kind}"]`).click();
      if (place) await page.mouse.click(at.x, at.y);
      if (picker) {
        const chooser = await picker;
        check("inserting an image opens the file picker", Boolean(chooser));
        await chooser?.setFiles({ name: "picture.png", mimeType: "image/png", buffer: PIXELS });
      }
      if (kind === "text") {
        await page.locator(`${canvasSelector} [contenteditable=true]`).waitFor({ timeout: 8000 }).catch(() => {});
        await type(page, "typed");
      }
      const made = fresh(before, await until(page, (all) => all.length > before.length))[0];
      await settled(page);
      check(`${kind} is inserted`, made && (made.widget ?? made.kind) === kind, made && { kind: made.kind, widget: made.widget });
      check(`${kind} shows its preview content`, Boolean(made) && await catalogPreview(page, made, kind));
      await deselect(page);
      await shot(page, kind);
    }
  },

  async "widget-checklist"(page, { check, shot }) {
    const block = await freshWidget(page, check, "note.checklist");
    const items = (entry) => Object.values(state(entry)?.items ?? {}).sort((a, b) => a.order - b.order);
    await changes(page, check, "typing in the new-task field adds a task", block.id, () => field(page, block.id, "new", "Buy milk"), (entry) => items(entry).some((item) => item.text === "Buy milk"));
    await changes(page, check, "a second task follows", block.id, () => field(page, block.id, "new", "Pay rent"), (entry) => items(entry).length === 2);
    const [first] = await regions(page, block.id, "check:");
    await changes(page, check, "pressing the checkbox ticks the task", block.id, () => region(page, block.id, first).click(), (entry) => items(entry).some((item) => item.checked));
    const [text] = await regions(page, block.id, "text:");
    await changes(page, check, "a task text is edited in place", block.id, () => field(page, block.id, text, "Buy oat milk"), (entry) => items(entry).some((item) => item.text === "Buy oat milk"));
    await changes(page, check, "the title is edited in place", block.id, () => field(page, block.id, "title", "Errands"), (entry) => state(entry).title === "Errands");
    const title = region(page, block.id, "title");
    check("committing the title returns focus to its widget button", await title.evaluate(element => element === document.activeElement));
    await page.keyboard.press("Space");
    const editor = blockElement(page, block.id).locator("input[data-ink-editor-overlay]");
    await editor.fill("Discard this title", { timeout: 5000 });
    await editor.press("Escape");
    await settled(page);
    check("cancelling the title edit returns focus to its widget button", await title.evaluate(element => element === document.activeElement));
    check("cancelling the title edit keeps the committed title", state(await current(page, block.id)).title === "Errands");
    check("the block shows what the document holds", (await blockElement(page, block.id).innerText()).includes("Buy oat milk"));
    await select(page, block.id);
    await openInspector(page);
    const lock = page.locator('[id$="note-inspector.locked.input"]').first();
    await changes(page, check, "the inspector locks the checklist", block.id, () => lock.click(), (entry) => entry?.locked === true);
    check("locked checklist fields and task buttons are disabled", await title.isDisabled() && await region(page, block.id, first).isDisabled());
    await changes(page, check, "the inspector unlocks the checklist", block.id, () => lock.click(), (entry) => entry?.locked === false);
    check("unlock restores checklist editing", await title.isEnabled() && await region(page, block.id, first).isEnabled());
    await shot(page, "checklist");
  },

  async "widget-kanban"(page, { check, shot }) {
    const block = await freshWidget(page, check, "note.kanban", [0.3, 0.3]);
    const columns = (entry) => Object.entries(state(entry)?.columns ?? {}).sort((a, b) => a[1].order - b[1].order);
    const cards = (entry) => Object.values(state(entry)?.cards ?? {});
    const initial = columns(block).length;
    await changes(page, check, "the column button adds a column", block.id, () => region(page, block.id, "addColumn").click(), (entry) => columns(entry).length === initial + 1);
    const [from, to] = columns(await current(page, block.id)).map(([id]) => id);
    await changes(page, check, "the column button adds a card", block.id, () => region(page, block.id, `addCard:${from}`).click(), (entry) => cards(entry).length === 1);
    const [cardText] = await regions(page, block.id, "cardText:");
    await changes(page, check, "a card is written in place", block.id, () => field(page, block.id, cardText, "Ship it"), (entry) => cards(entry)[0].text === "Ship it");
    const card = (await regions(page, block.id, "card:"))[0];
    const moved = await changes(
      page,
      check,
      "dragging the card onto the other column moves it",
      block.id,
      async () => {
        const grip = await region(page, block.id, card).boundingBox();
        const target = await region(page, block.id, `column:${to}`).boundingBox();
        await drag(page, { x: grip.x + 3, y: grip.y + grip.height / 2 }, { x: target.x + target.width / 2, y: target.y + target.height - 30 });
      },
      (entry) => cards(entry)[0]?.column === to,
    );
    check("the board itself did not move", moved.x === block.x && moved.y === block.y, { x: moved.x, y: moved.y });
    await changes(page, check, "Alt+Left moves the card back across columns", block.id, () => region(page, block.id, card).press("Alt+ArrowLeft"), (entry) => cards(entry)[0]?.column === from);
    await changes(page, check, "Alt+Right reorders a column", block.id, () => region(page, block.id, `column:${from}`).press("Alt+ArrowRight"), (entry) => columns(entry)[0]?.[0] === to && columns(entry)[1]?.[0] === from);
    await shot(page, "kanban");
  },

  async "widget-poll"(page, { check, shot }) {
    const block = await freshWidget(page, check, "note.poll");
    const options = (entry) => Object.values(state(entry)?.options ?? {});
    const votes = (entry) => options(entry).reduce((sum, item) => sum + Object.keys(item.votes ?? {}).length, 0);
    await changes(page, check, "the question is typed in place", block.id, () => field(page, block.id, "question", "Lunch?"), (entry) => state(entry).question === "Lunch?");
    await changes(page, check, "an answer is added", block.id, () => field(page, block.id, "new", "Pizza"), (entry) => options(entry).some((item) => item.label === "Pizza"));
    const [vote] = await regions(page, block.id, "vote:");
    await changes(page, check, "the vote button counts a vote", block.id, () => region(page, block.id, vote).click(), (entry) => votes(entry) === 1);
    await changes(page, check, "the vote can be withdrawn", block.id, () => region(page, block.id, vote.replace("vote:", "unvote:")).click(), (entry) => votes(entry) === 0);
    await shot(page, "poll");
  },

  async "widget-timer"(page, { check, shot }) {
    const block = await freshWidget(page, check, "note.timer");
    await changes(page, check, "the duration is edited in place", block.id, () => field(page, block.id, "duration", "00:30"), (entry) => state(entry).durationMs === 30000);
    await changes(page, check, "start runs the timer", block.id, () => region(page, block.id, "start").click(), (entry) => state(entry).state === "running");
    const clock = blockElement(page, block.id).getByRole("timer");
    const first = await clock.innerText();
    await page.waitForTimeout(2500);
    check("the shown time counts down", (await clock.innerText()) !== first, [first, await clock.innerText()]);
    const beforeTick = await canonical(page);
    await page.waitForTimeout(1500);
    check("a tick does not touch the document", (await canonical(page)) === beforeTick);
    await changes(page, check, "pause stops it", block.id, () => region(page, block.id, "pause").click(), (entry) => state(entry).state === "paused" && state(entry).accumulatedMs > 0);
    await changes(page, check, "reset clears it", block.id, () => region(page, block.id, "reset").click(), (entry) => state(entry).accumulatedMs === 0);
    await shot(page, "timer");
  },

  async "widget-code"(page, { check, shot }) {
    const block = await freshWidget(page, check, "note.code");
    await changes(page, check, "source code is typed in place with mod+enter", block.id, () => field(page, block.id, "source", "fn main() {}", `${mod}+Enter`), (entry) => state(entry).source === "fn main() {}");
    await changes(page, check, "the language is changed in place", block.id, () => field(page, block.id, "language", "python"), (entry) => state(entry).language === "python");
    check("the source is shown", (await blockElement(page, block.id).innerText()).includes("fn main() {}"));
    await shot(page, "code");
  },

  async "widget-chart"(page, { check, shot }) {
    const block = await freshWidget(page, check, "note.chart");
    const points = (entry) => Object.values(state(entry)?.points ?? {});
    await changes(page, check, "the add button adds a data point", block.id, () => region(page, block.id, "add").click(), (entry) => points(entry).length >= 1);
    const [value] = await regions(page, block.id, "value:");
    const [label] = await regions(page, block.id, "label:");
    await changes(page, check, "a value is typed", block.id, () => field(page, block.id, value, "42"), (entry) => points(entry).some((point) => point.value === 42));
    await changes(page, check, "a label is typed", block.id, () => field(page, block.id, label, "March"), (entry) => points(entry).some((point) => point.label === "March"));
    check("the chart draws", (await blockElement(page, block.id).locator("svg path").count()) > 0);
    await shot(page, "chart");
  },

  async "widget-bookmark"(page, { check, shot }) {
    const block = await freshWidget(page, check, "note.bookmark");
    await changes(page, check, "a link is pasted into the address field", block.id, () => field(page, block.id, "url", "https://example.org/page"), (entry) => state(entry).url === "https://example.org/page");
    await changes(page, check, "a title is typed", block.id, () => field(page, block.id, "title", "Example page"), (entry) => state(entry).title === "Example page");
    check("title and address are shown", /Example page/.test(await blockElement(page, block.id).innerText()));
    await shot(page, "bookmark");
  },

  async "widget-sticky-shape-frame"(page, { check, shot }) {
    const sticky = await freshWidget(page, check, "note.sticky", [0.2, 0.3]);
    await changes(page, check, "the sticky note takes text", sticky.id, () => field(page, sticky.id, "text", "remember", `${mod}+Enter`), (entry) => state(entry).text === "remember");
    await select(page, sticky.id);
    const colour = state(await current(page, sticky.id)).color;
    await changes(page, check, "its colour is changed in the inspector", sticky.id, () => option(page, "color", /^(Blue|Blau)$/), (entry) => state(entry).color !== colour);
    const shape = await insert(page, "note.shape", await spot(page, 0.45, 0.3));
    await changes(page, check, "a shape takes text", shape.id, () => field(page, shape.id, "text", "Idea", `${mod}+Enter`), (entry) => state(entry).text === "Idea");
    const frame = await insert(page, "note.frame", await spot(page, 0.7, 0.3));
    await changes(page, check, "a frame takes a title", frame.id, () => field(page, frame.id, "title", "Chapter 1"), (entry) => state(entry).title === "Chapter 1");
    await shot(page, "sticky-shape-frame");
  },

  async "widget-connector"(page, { check, shot }) {
    await clearNote(page);
    const a = await insert(page, "note.shape", await spot(page, 0.2, 0.3));
    const b = await insert(page, "note.shape", await spot(page, 0.55, 0.6));
    const link = await insert(page, "note.connector", await spot(page, 0.4, 0.15));
    check("a connector is inserted", link?.widget === "note.connector");
    const freeBefore = state(await current(page, link.id));
    const hit = blockElement(page, link.id).locator('path[stroke="transparent"]');
    const midpoint = await hit.evaluate((line) => {
      const point = line.getPointAtLength(line.getTotalLength() / 2).matrixTransform(line.getScreenCTM());
      return { x: point.x, y: point.y };
    });
    const freePath = await hit.getAttribute("d");
    await page.mouse.move(midpoint.x, midpoint.y);
    await page.mouse.down();
    await page.mouse.move(midpoint.x + 48, midpoint.y + 32, { steps: 10 });
    check("the free connector moves while held", (await hit.getAttribute("d")) !== freePath);
    await page.mouse.up();
    const movedTogether = (entry) => {
      const next = state(entry);
      if (!next?.from || !next.to) return false;
      const dx = next.from.x - freeBefore.from.x;
      const dy = next.from.y - freeBefore.from.y;
      return Math.hypot(dx, dy) > 1 && Math.abs(next.to.x - freeBefore.to.x - dx) < 0.01 && Math.abs(next.to.y - freeBefore.to.y - dy) < 0.01;
    };
    const freeMoved = byId(await until(page, (all) => movedTogether(byId(all, link.id))), link.id);
    check("both free endpoints commit the same displacement", movedTogether(freeMoved), state(freeMoved));
    await select(page, link.id);
    await changes(page, check, "its start is attached to the first shape", link.id, () => option(page, "fromBlock", new RegExp(a.name)), (entry) => state(entry).from.blockId === a.id);
    await changes(page, check, "its end is attached to the second shape", link.id, () => option(page, "toBlock", new RegExp(b.name), a.name === b.name ? 1 : 0), (entry) => state(entry).to.blockId === b.id);
    await deselect(page);
    const path = () => page.locator(`${canvasSelector} [data-ink-block-id="${link.id}"] path`).first().getAttribute("d");
    const before = await path();
    const box = await blockBox(page, b.id);
    await page.mouse.move(box.x + 8, box.y + 8);
    await page.mouse.down();
    await page.mouse.move(box.x + 150, box.y - 90, { steps: 10 });
    check("the connector follows while the shape is still dragged", (await path()) !== before, [before, await path()]);
    await page.mouse.up();
    await settled(page);
    check("the connector stays attached after the drop", state(await current(page, link.id)).to.blockId === b.id && (await path()) !== before);
    await shot(page, "connector");
  },

  async inspector(page, { check, shot }) {
    await clearNote(page);
    const block = await textBlock(page, await spot(page, 0.35, 0.4), "inspect me");
    await select(page, block.id);
    await openInspector(page);
    for (const [row, value, read] of [["x", 123, (b) => b.x], ["y", 45, (b) => b.y], ["width", 333, (b) => b.width], ["height", 111, (b) => b.height], ["rotation", 30, (b) => b.rotation], ["name", "Renamed block", (b) => b.name]]) {
      await settled(page);
      await inspect(page, row, value);
      const entry = byId(await until(page, (all) => read(byId(all, block.id)) === value), block.id);
      check(`the ${row} row edits the block`, read(entry) === value, read(entry));
    }
    await page.locator('[id$="note-inspector.locked.input"]').first().click();
    check("the locked switch locks the block", byId(await until(page, (all) => byId(all, block.id).locked === true), block.id).locked === true);
    await page.locator('[id$="note-inspector.locked.input"]').first().click();
    await page.locator('[id$="note-inspector.visible.input"]').first().click();
    check("the visible switch hides the block", byId(await until(page, (all) => byId(all, block.id).visible === false), block.id).visible === false);
    await settled(page);
    await inspect(page, "x", 200);
    await inspect(page, "y", 90);
    await settled(page, 4000);
    check("two rows edited one right after the other both stick", byId(await blocks(page), block.id).x === 200 && byId(await blocks(page), block.id).y === 90, [byId(await blocks(page), block.id).x, byId(await blocks(page), block.id).y]);
    await shot(page, "inspector");
  },

  async move(page, { check, shot }) {
    await clearNote(page);
    const block = await textBlock(page, await spot(page, 0.3, 0.3), "drag me");
    const sticky = await insert(page, "note.sticky", await spot(page, 0.3, 0.65));
    await deselect(page);
    const zoom = (await blockBox(page, sticky.id)).width / byId(await blocks(page), sticky.id).width;
    for (const [label, target, fx, fy] of [["a text block", block, 0.3, 0.5], ["a sticky note by its margin", sticky, 0.03, 0.03], ["a sticky note by its middle", sticky, 0.5, 0.5]]) {
      for (let attempt = 1; attempt <= 2; attempt += 1) {
        const before = byId(await blocks(page), target.id);
        const box = await blockBox(page, target.id);
        const from = { x: box.x + box.width * fx, y: box.y + box.height * fy };
        await drag(page, from, { x: from.x + 120, y: from.y + 40 });
        await page.waitForTimeout(6000);
        const after = byId(await blocks(page), target.id);
        const moved = [Math.round(after.x - before.x), Math.round(after.y - before.y)];
        check(`dragging ${label} moves it exactly as far as the pointer (try ${attempt})`, Math.abs(moved[0] - 120 / zoom) < 8 && Math.abs(moved[1] - 40 / zoom) < 8, { moved, expected: [Math.round(120 / zoom), Math.round(40 / zoom)] });
        await deselect(page);
      }
    }
    await shot(page, "moved");
  },

  async arrange(page, { check, shot }) {
    await clearNote(page);
    const made = [];
    for (const [index, at] of [[0.15, 0.2], [0.4, 0.4], [0.7, 0.65]].entries()) made.push(await textBlock(page, await spot(page, ...at), `block ${index + 1}`));
    const selectAll = async () => {
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.waitForTimeout(250);
    };
    const now = async () => {
      const all = await blocks(page);
      return made.map((block) => byId(all, block.id));
    };
    const order = async () => (await scene(page)).document.blocks.map((block) => block.id);
    for (const [key, label, holds] of [["Alt+a", "align left", (b) => new Set(b.map((x) => Math.round(x.x))).size === 1], ["Alt+w", "align top", (b) => new Set(b.map((x) => Math.round(x.y))).size === 1]]) {
      await selectAll();
      await page.keyboard.press(key);
      await settled(page);
      check(`${key} does ${label}`, holds(await now()), (await now()).map((b) => [b.x, b.y]));
      await page.keyboard.press(`${mod}+z`);
      await settled(page);
    }
    await selectAll();
    await page.keyboard.press("Alt+Shift+h");
    await settled(page);
    const [a, b, c] = (await now()).sort((left, right) => left.x - right.x);
    check("alt+shift+h distributes evenly", Math.abs(b.x - (a.x + a.width) - (c.x - (b.x + b.width))) < 1, [a.x, b.x, c.x]);
    await page.keyboard.press(`${mod}+z`);
    await selectAll();
    await (await tool(page, "align-bottom")).click();
    await settled(page);
    check("the toolbar aligns bottoms", new Set((await now()).map((x) => Math.round(x.y + x.height))).size === 1);
    await deselect(page);
    for (const [key, expected, label] of [[`${mod}+Shift+]`, (o) => o.at(-1) === made[0].id, "to front"], [`${mod}+Shift+[`, (o) => o[0] === made[0].id, "to back"], [`${mod}+]`, (o) => o[1] === made[0].id, "forward"], [`${mod}+[`, (o) => o[0] === made[0].id, "backward"]]) {
      await select(page, made[0].id);
      await page.keyboard.press(key);
      await settled(page);
      check(`${key} brings the block ${label}`, expected(await order()), await order());
    }
    await selectAll();
    await page.keyboard.press(`${mod}+g`);
    check("mod+g groups", (await until(page, (all) => all.some((x) => x.kind === "group"))).some((x) => x.kind === "group" && x.children.length === 3));
    await page.keyboard.press(`${mod}+Shift+g`);
    check("mod+shift+g ungroups", !(await until(page, (all) => !all.some((x) => x.kind === "group"))).some((x) => x.kind === "group"));
    await select(page, made[0].id);
    await page.keyboard.press(`${mod}+Shift+l`);
    check("mod+shift+l locks", byId(await until(page, (all) => byId(all, made[0].id).locked), made[0].id).locked === true);
    await page.keyboard.press(`${mod}+Alt+l`);
    check("mod+alt+l unlocks", byId(await until(page, (all) => !byId(all, made[0].id).locked), made[0].id).locked === false);
    const start = byId(await blocks(page), made[0].id);
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("Shift+ArrowDown");
    const nudged = byId(await until(page, (all) => byId(all, made[0].id).y !== start.y), made[0].id);
    check("arrows nudge and shift nudges further", nudged.x > start.x && nudged.y - start.y > nudged.x - start.x, [nudged.x - start.x, nudged.y - start.y]);
    const handle = page.locator('[data-ink-handle="se"]').first();
    const grip = centre(await handle.boundingBox());
    await drag(page, grip, { x: grip.x + 80, y: grip.y + 50 });
    check("the corner handle resizes", byId(await until(page, (all) => byId(all, made[0].id).width > nudged.width), made[0].id).width > nudged.width);
    const rotate = centre(await page.locator('[data-ink-handle="rotate"]').first().boundingBox());
    await drag(page, rotate, { x: rotate.x + 120, y: rotate.y + 60 });
    check("the rotate handle rotates", byId(await until(page, (all) => byId(all, made[0].id).rotation !== 0), made[0].id).rotation !== 0);
    await shot(page, "arranged");
  },

  async "text-styling"(page, { check, shot }) {
    await clearNote(page);
    const block = await textBlock(page, await spot(page, 0.35, 0.4), "style me");
    await select(page, block.id);
    const entry = async () => byId(await blocks(page), block.id);
    for (const mark of ["bold", "italic", "underline"]) {
      await (await tool(page, mark)).click();
      await settled(page);
      check(`the ${mark} button marks the text`, (await entry()).paragraphs[0].runs.every((run) => run[mark] === true), (await entry()).paragraphs);
    }
    await (await tool(page, "textSize")).selectOption("32");
    await (await tool(page, "text-center")).click();
    await settled(page);
    check("size and alignment apply", (await entry()).fontSize === 32 && (await entry()).align === "center", [(await entry()).fontSize, (await entry()).align]);
    page.once("dialog", (dialog) => dialog.accept("https://example.org"));
    await (await tool(page, "link")).click();
    await settled(page);
    check("a link is set", (await entry()).paragraphs[0].runs[0].link === "https://example.org", (await entry()).paragraphs[0].runs);
    const painted = await blockElement(page, block.id).evaluate((element) => {
      const run = [...element.querySelectorAll("*")].find((node) => node.childElementCount === 0 && node.textContent.includes("style"));
      const style = getComputedStyle(run);
      return { weight: style.fontWeight, style: style.fontStyle, size: style.fontSize };
    });
    check("the canvas shows the styles", Number(painted.weight) >= 600 && painted.style === "italic" && painted.size === "32px", painted);
    for (const kind of ["heading1", "bullet", "numbered", "check"]) {
      await (await tool(page, `kind-${kind}`)).click();
      const made = byId(await until(page, (all) => byId(all, block.id).paragraphs.every((paragraph) => paragraph.kind === kind)), block.id);
      check(`the paragraph menu makes a ${kind}`, made.paragraphs.every((paragraph) => paragraph.kind === kind), made.paragraphs);
    }
    await (await tool(page, "kind-plain")).click();
    await settled(page);
    for (const mark of ["bold", "italic", "underline", "strike"]) await (await tool(page, mark)).click().then(() => page.waitForTimeout(250));
    await settled(page, 4000);
    const quick = (await entry()).paragraphs[0].runs[0];
    check("four marks toggled in quick succession all take effect", !quick.bold && !quick.italic && !quick.underline && quick.strike === true, quick);
    await shot(page, "styled");
  },

  async tables(page, { check, shot }) {
    await clearNote(page);
    const block = await insert(page, "table", await spot(page, 0.35, 0.3));
    const entry = async () => byId(await blocks(page), block.id);
    const box = await blockBox(page, block.id);
    await page.mouse.dblclick(box.x + box.width / block.columns.length / 2, box.y + (box.height / (block.rows.length + 1)) * 1.5);
    const input = page.locator("#ink-table-cell-editor");
    await input.waitFor({ timeout: 8000 });
    await page.keyboard.type("A1", { delay: 80 });
    await page.keyboard.press("Tab");
    await page.keyboard.type("B1", { delay: 80 });
    await page.keyboard.press("Enter");
    await page.keyboard.press("Escape");
    await settled(page);
    check("cells are typed and tab moves on", (await entry()).rows[0][0].content === "A1" && (await entry()).rows[0][1].content === "B1", (await entry()).rows[0]);
    const cell = await blockElement(page, block.id).locator("tbody tr").first().locator("td").first().boundingBox();
    for (const [id, read, delta] of [["addRow", (b) => b.rows.length, 1], ["addColumn", (b) => b.columns.length, 1], ["addRowAbove", (b) => b.rows.length, 1], ["addColumnLeft", (b) => b.columns.length, 1], ["removeRow", (b) => b.rows.length, -1], ["removeColumn", (b) => b.columns.length, -1]]) {
      await page.mouse.click(cell.x + 10, cell.y + 8);
      const before = read(await entry());
      await (await tool(page, id)).click();
      await settled(page);
      check(`${id} changes the table by ${delta}`, read(await entry()) - before === delta, [before, read(await entry())]);
    }
    await page.mouse.click(cell.x + 10, cell.y + 8);
    await (await tool(page, "renameColumn")).click();
    await page.keyboard.type("Renamed");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Escape");
    await settled(page);
    check("a column is renamed", (await entry()).columns.includes("Renamed"), (await entry()).columns);
    await shot(page, "table");
  },

  async images(page, { check, shot }) {
    await clearNote(page);
    const images = (all) => all.filter((block) => block.kind === "image");
    const added = async (label, run) => {
      const before = images(await blocks(page)).length;
      await run();
      const all = images(await until(page, (now) => images(now).length > before));
      await settled(page);
      check(label, all.length === before + 1, all.length);
      if (all.length > before) {
        const shown = await blockElement(page, all.at(-1).id).locator("img").evaluate((img) => img.complete && img.naturalWidth).catch(() => 0);
        check(`${label}: the picture is painted`, shown > 0, shown);
      }
    };
    await added("the image tool picks a file", async () => {
      await utility(page, "Image", "Bild");
      const at = await spot(page, 0.2, 0.3);
      await chooseFile(page, () => page.mouse.click(at.x, at.y), { name: "picked.png", mimeType: "image/png", buffer: PIXELS });
    });
    await utility(page, "Direct", "Direkt");
    await added("a picture is pasted from the clipboard", async () => {
      await page.evaluate(async (base64) => {
        const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
        await navigator.clipboard.write([new ClipboardItem({ "image/png": new Blob([bytes], { type: "image/png" }) })]);
      }, PIXELS.toString("base64"));
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+v`);
    });
    await added("a picture file is dropped", async () => deliver(page, "drop", { files: [{ name: "dropped.png", type: "image/png", base64: PIXELS.toString("base64") }] }, await spot(page, 0.7, 0.7)));
    await shot(page, "images");
  },

  async math(page, { check, shot }) {
    await clearNote(page);
    const block = await insert(page, "math", await spot(page, 0.4, 0.4));
    if ((await page.locator(`${canvasSelector} [data-ink-editor-overlay] textarea`).count()) === 0) {
      await select(page, block.id);
      await (await tool(page, "editMath")).click();
    }
    const source = page.locator(`${canvasSelector} [data-ink-editor-overlay] textarea`).first();
    await source.fill("\\frac{a}{b}+\\sqrt{2}");
    await focusCanvas(page);
    check("the TeX source is stored", byId(await until(page, (all) => byId(all, block.id)?.tex === "\\frac{a}{b}+\\sqrt{2}"), block.id).tex === "\\frac{a}{b}+\\sqrt{2}");
    const text = await blockElement(page, block.id).innerText();
    check("the formula is typeset, not shown as source", (await blockElement(page, block.id).locator("math, mfrac, .katex, svg").count()) > 0 && !text.includes("\\frac"), text);
    await shot(page, "math");
  },

  async pencil(page, { check, shot }) {
    await clearNote(page);
    const strokes = (all) => all.filter((block) => block.kind === "stroke");
    await utility(page, "Pencil", "Stift");
    const colourControls = await page.locator('[aria-label="Ink colour"]').count();
    check("the pencil offers a colour choice before drawing", colourControls > 0, colourControls);
    const start = await spot(page, 0.2, 0.65);
    await page.mouse.move(start.x, start.y);
    await page.mouse.down();
    for (let index = 1; index <= 40; index += 1) await page.mouse.move(start.x + index * 12, start.y + Math.sin(index / 3) * 20);
    await page.mouse.up();
    await settled(page);
    const drawn = strokes(await until(page, (all) => strokes(all).length === 1));
    check("a pencil drag draws one stroke", drawn.length === 1 && drawn[0].points.length > 5, drawn[0]?.points.length);
    await utility(page, "Direct", "Direkt");
    const on = { x: start.x + 240, y: start.y + Math.sin(20 / 3) * 20 };
    await page.mouse.click(on.x, on.y);
    await (await tool(page, "ui.ink.colorRed")).click();
    await (await tool(page, "inkWidth")).selectOption("8");
    await settled(page);
    const red = strokes(await blocks(page))[0];
    check("the stroke is coloured and widened", red.color[0] > 0.8 && red.color[2] < 0.3 && red.strokeWidth === 8, [red.color, red.strokeWidth]);
    await shot(page, "pencil-red");
    await utility(page, "Point Eraser", "Punkt-Radiergummi");
    await drag(page, await spot(page, 0.4, 0.55), await spot(page, 0.4, 0.75), { steps: 20 });
    check("the point eraser splits the stroke", strokes(await until(page, (all) => strokes(all).length === 2)).length === 2);
    await utility(page, "Stroke Eraser", "Strich-Radiergummi");
    await drag(page, await spot(page, 0.25, 0.55), await spot(page, 0.25, 0.8), { steps: 20 });
    check("the stroke eraser removes a whole stroke", strokes(await until(page, (all) => strokes(all).length === 1)).length === 1);
  },

  async "undo-redo"(page, { check, shot }) {
    await clearNote(page);
    const states = [await settled(page)];
    const labels = [];
    const step = async (label, run) => {
      await run();
      const next = await settled(page);
      if (next === states.at(-1)) return check(`${label} changes the document`, false);
      states.push(next);
      labels.push(label);
    };
    let text;
    await step("insert text", async () => (text = await textBlock(page, await spot(page, 0.2, 0.25), "one")));
    if (states.length > 1) {
      await step("move", async () => {
        await deselect(page);
        const box = await blockBox(page, text.id);
        await drag(page, centre(box), { x: box.x + 200, y: box.y + 120 });
      });
      await step("resize", async () => {
        const grip = centre(await page.locator('[data-ink-handle="se"]').first().boundingBox());
        await drag(page, grip, { x: grip.x + 60, y: grip.y + 40 });
      });
      await step("rotate", async () => {
        const grip = centre(await page.locator('[data-ink-handle="rotate"]').first().boundingBox());
        await drag(page, grip, { x: grip.x + 100, y: grip.y + 60 });
      });
      await step("style", async () => (await tool(page, "bold")).click());
      await step("duplicate from the keyboard right after a toolbar click", () => page.keyboard.press(`${mod}+d`));
      await focusCanvas(page);
      if (!labels.at(-1)?.startsWith("duplicate")) await step("duplicate", () => page.keyboard.press(`${mod}+d`));
      await step("nudge", () => page.keyboard.press("Shift+ArrowRight"));
      await step("delete", () => page.keyboard.press("Delete"));
      await step("lock", async () => {
        await select(page, text.id);
        await focusCanvas(page);
        await page.keyboard.press(`${mod}+Shift+l`);
      });
      await step("unlock", () => page.keyboard.press(`${mod}+Alt+l`));
    }
    let list;
    await step("insert checklist", async () => (list = await insert(page, "note.checklist", await spot(page, 0.6, 0.3))));
    await step("add task", () => field(page, list.id, "new", "task"));
    await step("insert table", async () => insert(page, "table", await spot(page, 0.6, 0.65)));
    await step("insert math", async () => {
      await insert(page, "math", await spot(page, 0.2, 0.65));
      await focusCanvas(page);
    });
    await step("draw", async () => {
      await utility(page, "Pencil", "Stift");
      await drag(page, await spot(page, 0.4, 0.82), await spot(page, 0.7, 0.9), { steps: 20 });
      await utility(page, "Direct", "Direkt");
    });
    await step("group", async () => {
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.waitForTimeout(1200);
      await page.keyboard.press(`${mod}+g`);
    });
    await step("ungroup", () => page.keyboard.press(`${mod}+Shift+g`));
    await step("reorder", async () => {
      await deselect(page);
      await select(page, list.id);
      await page.keyboard.press(`${mod}+Shift+[`);
    });
    await deselect(page);
    for (let index = states.length - 2; index >= 0; index -= 1) {
      for (let press = 0; press < (labels[index] === "insert text" ? 2 : 1); press += 1) await page.keyboard.press(`${mod}+z`);
      const now = await settled(page);
      check(`undo of "${labels[index]}" restores the exact document`, now === states[index], now === states[index] ? undefined : { want: states[index].slice(0, 200), got: now.slice(0, 200) });
      if (now !== states[index]) break;
    }
    for (let index = 1; index < states.length; index += 1) {
      for (let press = 0; press < (labels[index - 1] === "insert text" ? 2 : 1); press += 1) await page.keyboard.press(`${mod}+Shift+z`);
      const now = await settled(page);
      check(`redo of "${labels[index - 1]}" restores the exact document`, now === states[index], now === states[index] ? undefined : { want: states[index].slice(0, 200), got: now.slice(0, 200) });
      if (now !== states[index]) break;
    }
    await shot(page, "redone");
  },

  async clipboard(page, { check }) {
    await clearNote(page);
    const block = await textBlock(page, await spot(page, 0.3, 0.3), "copy me");
    await deselect(page);
    await select(page, block.id);
    await page.keyboard.press(`${mod}+c`);
    check("copy puts readable text on the clipboard", (await page.evaluate(() => navigator.clipboard.readText())) === "copy me", await page.evaluate(() => navigator.clipboard.readText()));
    const at = await spot(page, 0.7, 0.6);
    await page.mouse.move(at.x, at.y);
    await page.keyboard.press(`${mod}+v`);
    const all = await until(page, (now) => now.length === 2);
    check("paste adds one copy with the same words", all.length === 2 && all.every((entry) => plain(entry) === "copy me"), all.map(plain));
    const copy = all.find((entry) => entry.id !== block.id);
    const selected = copy && await blockElement(page, copy.id).and(page.locator('[aria-current="true"]')).waitFor({ timeout: 8000 }).then(() => true, () => false);
    check("paste selects the new copy", Boolean(selected), copy?.id);
    if (!selected) return;
    await page.keyboard.press(`${mod}+x`);
    const kept = await until(page, (now) => now.length === 1);
    check("cut removes the selected copy and keeps the original", kept.length === 1 && kept[0]?.id === block.id, kept.map((entry) => entry.id));
    if (kept[0]?.id !== block.id) return;
    await page.keyboard.press(`${mod}+v`);
    check("paste after cut brings it back", (await until(page, (now) => now.length === 2)).length === 2);
    await select(page, block.id);
    await page.keyboard.press(`${mod}+d`);
    check("mod+d duplicates", (await until(page, (now) => now.length === 3)).length === 3);
    await page.evaluate(() => navigator.clipboard.writeText("from elsewhere"));
    await deselect(page);
    await page.keyboard.press(`${mod}+v`);
    check("text from elsewhere is pasted as a text block", (await until(page, (now) => now.some((entry) => plain(entry) === "from elsewhere"))).some((entry) => plain(entry) === "from elsewhere"));
  },

  async find(page, { check, shot }) {
    await clearNote(page);
    await textBlock(page, await spot(page, 0.3, 0.3), "needle in the stack");
    await deselect(page);
    const box = await canvasBox(page);
    await page.mouse.move(box.x + 300, box.y + 300);
    await page.mouse.wheel(3000, 2000);
    await page.waitForTimeout(2500);
    const before = (await scene(page)).document.camera;
    await focusCanvas(page);
    await page.keyboard.press(`${mod}+f`);
    const input = page.locator('[id$="ui.find.input"]');
    check("mod+f opens find", await input.waitFor({ timeout: 5000 }).then(() => true, () => false));
    await input.fill("needle");
    const hit = page.getByRole("option", { name: /needle|Text/ }).first();
    check("find lists the block by its text", await hit.waitFor({ timeout: 5000 }).then(() => true, () => false), await page.locator('[role="dialog"]').last().innerText().catch(() => ""));
    await shot(page, "find");
    if (!(await hit.count())) return;
    await hit.click();
    await page.waitForTimeout(1500);
    check("picking a result brings the block into view", JSON.stringify((await scene(page)).document.camera) !== JSON.stringify(before) && (await page.getByText("needle in the stack").first().isVisible()));
  },
};
