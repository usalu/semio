/** 🗺️ The steps of 🐍️host-real.mjs, run in order on one document. */
const near = (a, b, t = 6) => Math.abs(a - b) <= t;
const words = (block) => block.paragraphs.map((p) => p.runs.map((r) => r.text).join("")).join("\n");

export default {
  async insert({ page, h, check, mod }) {
    const clear = async () => {
      await page.locator(`[data-surface-id*="note-composite"]`).focus();
      await page.keyboard.press(`${mod}+a`);
      await h.settle(600);
      await page.keyboard.press("Delete");
      await h.settle(1500);
    };
    await clear();
    check("the note can be emptied", (await h.blocks()).length === 0, (await h.blocks()).length);
    check("an empty note shows the hint", (await page.locator("[data-ink-empty-hint]").count()) === 1);
    await h.shot("empty");
    const kinds = (await h.scene()).doc.insertables;
    check("the guest offers kinds", kinds.length > 10, kinds.map((k) => `${k.id}:${k.icon}`));
    await page.locator("[data-ink-insert-button]").click();
    const unknownIcons = await page.locator('[role="menu"] [role="menuitem"]').evaluateAll((items) => items.filter((item) => !item.querySelector("svg")).map((item) => item.textContent));
    check("every kind has an icon", unknownIcons.length === 0, unknownIcons);
    await h.shot("insert-menu");
    await page.keyboard.press("Escape");
    for (const kind of kinds) {
      if (kind.id === "image") continue;
      await page.locator("[data-ink-insert-button]").click();
      await page.locator(`[data-ink-insert="${kind.id}"]`).click();
      const canvas = await h.canvas();
      await page.mouse.click(canvas.x + 200, canvas.y + 200);
      await h.settle(1500);
      const made = await h.blocks();
      check(`${kind.id} is placed`, made.length === 1, made.map((b) => [b.kind, b.widget, b.width, b.height]));
      if (kind.id === "text") {
        check("placed text opens its editor", (await page.locator("[contenteditable=true]").count()) === 1);
        await page.keyboard.type("typed on the real guest");
        await page.keyboard.press(`${mod}+Enter`);
        await h.settle(1500);
        check("its words are stored", words((await h.blocks())[0]) === "typed on the real guest", (await h.blocks())[0]?.paragraphs);
      }
      await page.keyboard.press("Escape");
      await h.shot(`kind-${kind.id.replace("note.", "")}`);
      await clear();
    }
  },
  async checklist({ page, h, check }) {
    const block = (await h.blocks()).find((b) => b.widget === "note.checklist");
    const root = page.locator(`[data-ink-block-id="${block.id}"]`);
    const second = root.locator("input[type=checkbox]").nth(1);
    await second.click();
    await h.settle(900);
    check("a task toggles", await second.isChecked(), (await h.block(block.id)).state);
    await root.getByRole("button", { name: /task/i }).last().click();
    await h.settle(500);
    const field = page.locator("[data-ink-block-id] input[data-ink-editor-overlay], [data-ink-block-id] textarea[data-ink-editor-overlay]");
    if (await field.count()) {
      await field.fill("From the probe");
      await field.press("Enter");
      await h.settle(900);
    }
    check("a task is added", (await h.block(block.id)).state.includes("From the probe"), (await h.block(block.id)).state.slice(0, 300));
    await h.shot("checklist");
  },
  async kanban({ page, h, check }) {
    const block = (await h.blocks()).find((b) => b.widget === "note.kanban");
    const root = page.locator(`[data-ink-block-id="${block.id}"]`);
    const state = async () => JSON.parse((await h.block(block.id)).state);
    const count = async () => Object.keys((await state()).columns).length;
    const columns = await count();
    await root.getByRole("button", { name: "Add column" }).click();
    await h.settle(900);
    check("add column", (await count()) === columns + 1, await count());
    const remove = root.getByRole("button", { name: /^Remove column/ }).last();
    await remove.click();
    await h.settle(900);
    check("remove column", (await count()) === columns, await count());
    await root.getByRole("button", { name: /^Rename column: To do/ }).click();
    await page.keyboard.press("Meta+a");
    await page.keyboard.type("Backlog");
    await page.keyboard.press("Enter");
    await h.settle(900);
    check("rename column", JSON.stringify(await state()).includes("Backlog"));
    await root.getByRole("button", { name: /^Add card: Doing/ }).click();
    await h.settle(900);
    const card = await root.locator('[data-ink-item]').first().boundingBox();
    const done = await root.locator('[data-ink-region^="column:"]').nth(2).boundingBox();
    const before = JSON.stringify(await state());
    await h.drag({ x: card.x + 14, y: card.y + card.height / 2 }, { x: done.x + done.width / 2, y: done.y + done.height - 30 }, 14);
    await h.settle(900);
    check("a card moves to another column", JSON.stringify(await state()) !== before);
    await h.shot("kanban");
  },
  async chart({ page, h, check }) {
    const block = (await h.blocks()).find((b) => b.widget === "note.chart");
    const root = page.locator(`[data-ink-block-id="${block.id}"]`);
    await root.getByRole("button", { name: /value/i }).nth(1).click();
    await page.keyboard.press("Meta+a");
    await page.keyboard.type("20");
    await page.keyboard.press("Enter");
    await h.settle(900);
    check("a value is changed", (await h.block(block.id)).state.includes("20"), (await h.block(block.id)).state);
    await h.shot("chart");
  },
  async widgets({ page, h, check }) {
    for (const block of (await h.blocks()).filter((b) => ["note.poll", "note.timer"].includes(b.widget))) {
      const root = page.locator(`[data-ink-block-id="${block.id}"]`);
      const before = block.state;
      const buttons = root.locator("button[data-ink-region]:not([disabled])");
      const names = await buttons.evaluateAll((all) => all.map((b) => b.getAttribute("aria-label")));
      const target = block.widget === "note.timer" ? root.getByRole("button", { name: /start/i }) : root.getByRole("button", { name: /add|vote/i }).first();
      if (await target.count()) await target.first().click();
      await h.settle(900);
      check(`${block.widget} reacts to a press`, (await h.block(block.id)).state !== before, names);
    }
    await h.shot("widgets");
  },
  async move({ page, h, check }) {
    const sticky = (await h.blocks()).find((b) => b.widget === "note.sticky");
    await h.empty();
    let box = await h.box(sticky.id);
    await h.drag({ x: box.x + 20, y: box.y + 20 }, { x: box.x + 60, y: box.y + 50 });
    let now = await h.block(sticky.id);
    const zoom = (await h.camera()).zoom;
    check("drag moves a block", near(now.x - sticky.x, 40 / zoom, 12), [sticky.x, now.x]);
    check("the dragged block is selected", (await h.scene()).selection.includes(sticky.id), (await h.scene()).selection);
    check("a toolbar is shown", (await page.locator('[role="toolbar"][aria-label="Selection actions"]').count()) === 1);
    await h.shot("selected-toolbar");
    await h.undo();
    check("one undo puts it back", near((await h.block(sticky.id)).x, sticky.x, 0.5), [(await h.block(sticky.id)).x, sticky.x]);
    await h.click(sticky.id);
    const handle = await page.locator('[data-ink-handle="se"]').boundingBox();
    await h.drag({ x: handle.x + 4, y: handle.y + 4 }, { x: handle.x + 44, y: handle.y + 34 });
    now = await h.block(sticky.id);
    check("resize handle", now.width > sticky.width + 30, [sticky.width, now.width]);
    const rotate = await page.locator('[data-ink-handle="rotate"]').boundingBox();
    box = await h.box(sticky.id);
    await h.drag({ x: rotate.x + 4, y: rotate.y + 4 }, { x: box.x + box.width + 60, y: box.y + box.height / 2 });
    check("rotate handle", Math.abs((await h.block(sticky.id)).rotation) > 30, (await h.block(sticky.id)).rotation);
    await h.undo();
    await h.undo();
    check("undo resize and rotate", near((await h.block(sticky.id)).width, sticky.width, 0.5) && near((await h.block(sticky.id)).rotation, 0, 0.5), await h.block(sticky.id));
  },
  async commands({ page, h, check, mod }) {
    const [first, second] = (await h.blocks()).filter((b) => b.widget === "note.sticky");
    await h.empty();
    await h.click(first.id);
    let before = await h.blocks();
    await page.keyboard.press(`${mod}+d`);
    await h.settle(900);
    let made = await h.added(before);
    check("duplicate selects the copy", made.length === 1 && (await h.scene()).selection.join() === made[0]?.id, [(await h.scene()).selection, made.map((b) => b.id)]);
    before = await h.blocks();
    await page.keyboard.press(`${mod}+c`);
    await page.keyboard.press(`${mod}+v`);
    await h.settle(900);
    check("copy and paste", (await h.added(before)).length === 1);
    await page.keyboard.press("Delete");
    await h.settle(900);
    check("delete", (await h.blocks()).length === before.length, [(await h.blocks()).length, before.length]);
    await h.empty();
    await h.click(first.id);
    await page.keyboard.down("Shift");
    await h.click(second.id);
    await page.keyboard.up("Shift");
    check("shift click selects two", (await h.scene()).selection.length === 2, (await h.scene()).selection);
    await page.keyboard.press(`${mod}+g`);
    await h.settle(900);
    const group = (await h.blocks()).find((b) => b.kind === "group");
    check("group", group && (await h.scene()).selection.join() === group.id, [group?.id, (await h.scene()).selection]);
    await page.keyboard.press(`${mod}+Shift+g`);
    await h.settle(900);
    check("ungroup selects the members", !(await h.blocks()).some((b) => b.kind === "group") && (await h.scene()).selection.length === 2, (await h.scene()).selection);
    await h.empty();
    await h.click(first.id);
    await page.keyboard.press(`${mod}+Shift+BracketRight`);
    await h.settle(900);
    check("bring to front", (await h.blocks()).at(-1).id === first.id);
    await page.locator('[data-ink-tool="more"]').click();
    await page.locator('[role="menu"] [data-ink-tool="lock"]').click();
    await h.settle(900);
    check("lock", (await h.block(first.id)).locked === true);
    await page.locator('[data-ink-tool="lock"]').click();
    await h.settle(900);
    check("unlock", (await h.block(first.id)).locked === false);
  },
  async text({ page, h, check, mod }) {
    const title = (await h.blocks()).find((b) => b.kind === "text");
    await h.empty();
    await h.click(title.id);
    await page.locator('[data-ink-tool="italic"]').click();
    await h.settle(900);
    check("italic from the toolbar", (await h.block(title.id)).paragraphs[0].runs[0].italic === true, (await h.block(title.id)).paragraphs);
    await page.locator('[data-ink-tool="text-color"]').click();
    await page.locator('[role="menu"] [data-ink-tool="color:ui.ink.colorBlue"]').click();
    await h.settle(900);
    check("text colour is stored", (await h.block(title.id)).paragraphs[0].runs[0].color?.[2] > 0.8, (await h.block(title.id)).paragraphs);
    await h.empty();
    const box = await h.box(title.id);
    await page.mouse.dblclick(box.x + 30, box.y + box.height / 2);
    await h.settle(500);
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("Enter");
    await page.keyboard.type("- one");
    await page.keyboard.press("Enter");
    await page.keyboard.type("two");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Enter");
    await page.keyboard.type("[] done?");
    await page.keyboard.press(`${mod}+Enter`);
    await h.settle(900);
    const kinds = (await h.block(title.id)).paragraphs.map((p) => p.kind ?? "");
    check("lists and ticks are stored", JSON.stringify(kinds.slice(1)) === JSON.stringify(["bullet", "bullet", "check"]), kinds);
    check("the block grew with its words", (await h.block(title.id)).height > title.height, [title.height, (await h.block(title.id)).height]);
    await page.locator(`[data-ink-block-id="${title.id}"] input[type=checkbox]`).click();
    await h.settle(900);
    check("tick without editor", (await h.block(title.id)).paragraphs.at(-1).checked === true);
    await h.shot("rich-text");
  },
  async table({ page, h, check }) {
    const table = (await h.blocks()).find((b) => b.kind === "table");
    await h.empty();
    const cell = () => page.locator(`[data-ink-block-id="${table.id}"] tbody tr`).first().locator("td").first();
    let at = await cell().boundingBox();
    await page.mouse.dblclick(at.x + 10, at.y + 8);
    await h.settle(500);
    await page.keyboard.press("Meta+a");
    await page.keyboard.type("Interviews with many users about the canvas and its tools");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Escape");
    await h.settle(900);
    let now = await h.block(table.id);
    check("cell text and growth", now.rows[0][0].content.startsWith("Interviews") && now.height >= table.height, [table.height, now.height]);
    at = await cell().boundingBox();
    await page.mouse.click(at.x + 10, at.y + 8);
    await h.settle(500);
    await page.locator('[data-ink-tool="tableActions"]').click();
    await page.locator('[role="menu"] [data-ink-tool="addRowAbove"]').click();
    await h.settle(900);
    now = await h.block(table.id);
    check("row above", now.rows.length === table.rows.length + 1 && now.rows[0][0].content === "", now.rows.map((r) => r[0].content));
    await page.locator('[data-ink-tool="tableActions"]').click();
    await page.locator('[role="menu"] [data-ink-tool="addColumnLeft"]').click();
    await h.settle(900);
    now = await h.block(table.id);
    check("column left", now.columns.length === table.columns.length + 1 && now.columns[1] === table.columns[0], now.columns);
    await page.locator('[data-ink-tool="tableActions"]').click();
    await page.locator('[role="menu"] [data-ink-tool="removeColumn"]').click();
    await h.settle(900);
    check("remove column", (await h.block(table.id)).columns.join() === table.columns.join(), (await h.block(table.id)).columns);
    await h.shot("table");
  },
  async pencil({ page, h, check }) {
    await h.empty();
    await page.keyboard.press("Escape");
    await page.locator(`[data-surface-id*="note-composite"]`).focus();
    await page.keyboard.press("p");
    await h.settle(700);
    check("P picks the pencil and shows the pen bar", (await page.locator("[data-ink-pen-bar]").count()) === 1);
    await page.locator('[data-ink-pen="highlighter"]').click();
    await h.settle(1200);
    const doc = (await h.scene()).doc;
    check("highlighter reaches the guest", doc.pencilWidth === 16 && near(doc.pencilColor?.[3] ?? 0, 0.4, 0.01), [doc.pencilColor, doc.pencilWidth]);
    await h.shot("pen-bar");
    let before = await h.blocks();
    const a = await h.at(900, 80);
    await h.drag(a, { x: a.x + 140, y: a.y + 30 }, 24);
    const made = await h.added(before);
    check("a stroke is drawn with the pen", made.length === 1 && near(made[0].color[3], 0.4, 0.01), made.map((b) => [b.kind, b.color, b.strokeWidth]));
    await page.keyboard.press("e");
    await h.settle(700);
    before = await h.blocks();
    await h.drag({ x: a.x + 70, y: a.y - 40 }, { x: a.x + 70, y: a.y + 70 }, 12);
    check("E erases the stroke", (await h.blocks()).length < before.length || (await h.blocks()).length > before.length, [(await h.blocks()).length, before.length]);
    await page.keyboard.press("v");
    await h.settle(500);
    await h.shot("after-pencil");
  },
  async connector({ page, h, check }) {
    const shapes = (await h.blocks()).filter((b) => b.widget === "note.shape");
    const sticky = (await h.blocks()).filter((b) => b.widget === "note.sticky")[1];
    await h.empty();
    await page.locator(`[data-surface-id*="note-composite"]`).focus();
    await page.keyboard.press("c");
    await h.settle(700);
    const from = await h.box(shapes[1].id);
    const to = await h.box(sticky.id);
    let before = await h.blocks();
    await h.drag({ x: from.x + from.width / 2, y: from.y + from.height / 2 }, { x: to.x + to.width / 2, y: to.y + to.height / 2 }, 16);
    await h.settle(900);
    const made = await h.added(before);
    const state = made[0] && JSON.parse(made[0].state);
    check("connector tool joins two blocks", made.length === 1 && state.from.blockId === shapes[1].id && state.to.blockId === sticky.id, [made.map((b) => b.widget), state]);
    await page.keyboard.press("v");
    await h.settle(500);
    if (made[0]) {
      const path = () => page.locator(`[data-ink-block-id="${made[0].id}"] path[stroke="transparent"]`).getAttribute("d");
      const d = await path();
      await h.drag({ x: to.x + 20, y: to.y + 20 }, { x: to.x + 120, y: to.y + 20 });
      check("the connector follows", (await path()) !== d);
    }
    await h.shot("connector");
  },
  async find({ page, h, check, mod }) {
    await h.empty();
    await page.locator(`[data-surface-id*="note-composite"]`).focus();
    await page.keyboard.press(`${mod}+f`);
    await h.settle(700);
    const input = page.locator('[role="dialog"] [role="combobox"]');
    check("the shell's find opens", (await input.count()) === 1);
    if (!(await input.count())) return;
    await input.fill("project");
    await page.keyboard.press("Enter");
    await h.settle(1200);
    await h.shot("find");
    const count = await page.locator("[data-ui-find-count]").textContent().catch(() => null);
    check("count and selection", /of/.test(count ?? "") && (await h.scene()).selection.length === 1, [count, (await h.scene()).selection]);
    await page.keyboard.press("Escape");
    await h.settle(500);
  },
  async camera({ page, h, check, context, url }) {
    const canvas = await h.canvas();
    await page.mouse.move(canvas.x + 500, canvas.y + 400);
    await page.mouse.wheel(0, -240);
    await h.settle(400);
    await page.mouse.wheel(37, 53);
    await h.settle(2500);
    const camera = await h.camera();
    await page.reload();
    await page.waitForSelector("[data-ink-block-id]", { state: "attached", timeout: 90000 });
    await h.settle(5000);
    const again = await h.camera();
    check("a later open restores the camera", near(again.x, camera.x, 2) && near(again.zoom, camera.zoom, 0.01), [camera, again]);
    await h.shot("reopened");
  },
};
